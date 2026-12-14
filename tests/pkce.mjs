import { launch, base, env } from "./harness.mjs";
import { randomBytes, createHash } from "node:crypto";
import assert from "node:assert/strict";
import fs from "node:fs";
import http from "node:http";
const server = http.createServer((req, res) => {
  res.writeHead(200, {
    "Content-Type": "text/plain",
    "Cache-Control": "no-store",
  });
  res.end("Authorization received");
});
const b = await launch();
try {
  const p = await b.newPage({ ignoreHTTPSErrors: true });
  const url = "https://127.0.0.1:19444/realms/shop/protocol/openid-connect";
  const redirect = "http://127.0.0.1:19445/callback";
  const verifier = randomBytes(48).toString("base64url");
  const state = randomBytes(24).toString("base64url");
  const challenge = createHash("sha256").update(verifier).digest("base64url");
  const query = new URLSearchParams({
    client_id: "shop-api-client",
    redirect_uri: redirect,
    response_type: "code",
    scope: "openid profile",
    state,
    code_challenge: challenge,
    code_challenge_method: "S256",
  });
  await new Promise((resolve, reject) =>
    server.on("error", reject).listen(19445, "127.0.0.1", resolve),
  );
  await p.goto(url + "/auth?" + query);
  await p.locator("#username").fill("olive");
  await p.locator("#password").fill(env.DEMO_SECRET);
  await p.locator("#kc-login").click();
  await p.waitForURL(
    (u) => u.origin === "http://127.0.0.1:19445" && u.pathname === "/callback",
  );
  const params = new URL(p.url()).searchParams;
  assert.equal(params.get("state"), state);
  const r = await p.request.post(url + "/token", {
    form: {
      client_id: "shop-api-client",
      grant_type: "authorization_code",
      code: params.get("code"),
      redirect_uri: redirect,
      code_verifier: verifier,
    },
  });
  assert.equal(r.status(), 200);
  const { access_token, id_token, refresh_token, expires_in } = await r.json();
  assert.ok(expires_in > 0 && expires_in <= 120);
  const status = async (token) =>
    (
      await p.request.get(base + "/api/shop", {
        headers: {
          accept: "application/json",
          authorization: "Bearer " + token,
        },
      })
    ).status();
  assert.equal(await status(access_token), 200);
  assert.equal(await status(id_token), 401);
  const logout = await p.request.post(url + "/logout", {
    form: { client_id: "shop-api-client", refresh_token },
  });
  assert.equal(logout.status(), 204);
  const refresh = await p.request.post(url + "/token", {
    form: {
      client_id: "shop-api-client",
      grant_type: "refresh_token",
      refresh_token,
    },
  });
  assert.equal(refresh.status(), 400);
  console.log(
    "Public PKCE, token type, lifetime and refresh revocation passed",
  );
  if (process.env.LONG_API === "1") {
    await new Promise((resolve) =>
      setTimeout(resolve, (expires_in + 1) * 1000),
    );
    assert.equal(await status(access_token), 401);
    console.log("Expired API token refused");
  }
  fs.mkdirSync("target/evidence", { recursive: true });
  fs.writeFileSync(
    "target/evidence/api.json",
    JSON.stringify({
      expires_in,
      observed_expiry: process.env.LONG_API === "1",
    }),
  );
} finally {
  server.close();
  await b.close();
}
