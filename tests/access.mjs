// Exercise real back-channel logout and fail-closed identity freshness.
import { login, launch, base, env } from "./harness.mjs";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
const browser = await launch();
const idp = "https://127.0.0.1:19444";
const admin = idp + "/admin/realms/shop";
const metrics = {};
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
function control(...args) {
  execFileSync("infra/control", args, { stdio: "pipe" });
}
let paused = false;
try {
  const sibling = await login(browser, "alex");
  const api = sibling.request;
  const token = await api.post(
    idp + "/realms/master/protocol/openid-connect/token",
    {
      form: {
        client_id: "admin-cli",
        username: "admin",
        password: env.ADMIN_SECRET,
        grant_type: "password",
      },
    },
  );
  assert.equal(token.status(), 200);
  const headers = {
    authorization: "Bearer " + (await token.json()).access_token,
  };
  assert.equal(
    (
      await api.get(base + "/api/shop", {
        headers: { ...headers, accept: "application/json" },
      })
    ).status(),
    401,
  );
  const [{ id }] = await (
    await api.get(admin + "/users?username=alex&exact=true", { headers })
  ).json();
  const sessions = async () =>
    new Set(
      (
        await (
          await api.get(admin + "/users/" + id + "/sessions", { headers })
        ).json()
      ).map((s) => s.id),
    );
  const before = await sessions();
  const current = await login(browser, "alex");
  const session = [...(await sessions())].find((s) => !before.has(s));
  assert.ok(session);
  for (const role of ["merchant", "picker", "customer"]) {
    await current.goto(base + "/?role=" + role);
    assert.equal(await current.locator("body").getAttribute("data-role"), role);
  }
  const ws = current.waitForEvent("websocket");
  await current.reload();
  const socket = await ws;
  await current.locator("#sync.online").waitFor();
  const closed = socket
    .waitForEvent("close", { timeout: 4000 })
    .then(() => Date.now());
  const start = Date.now();
  const revoke = await api.delete(admin + "/sessions/" + session, { headers });
  assert.equal(revoke.status(), 204);
  const status = async (p) =>
    (
      await p.request.get(base + "/live", {
        headers: { accept: "application/json" },
      })
    ).status();
  metrics.disconnectMs = (await closed) - start;
  assert.ok([401, 403].includes(await status(current)));
  assert.equal(await status(sibling), 200);
  console.log(
    "IdP logout closed the scoped socket in",
    metrics.disconnectMs,
    "ms",
  );
  assert.ok(metrics.disconnectMs < 1000);
  const unauthenticated = await browser.newContext({ ignoreHTTPSErrors: true });
  const response = await unauthenticated.request.get(base + "/api/shop", {
    headers: { accept: "application/json", authorization: "Bearer invalid" },
  });
  assert.equal(response.status(), 401);
  const forged = await api.post(base + "/api/logout", {
    form: { logout_token: "invalid" },
  });
  assert.equal(forged.status(), 400);
  console.log("Forged tokens rejected and sibling session preserved");
  if (process.env.LONG_ACCESS === "1") {
    // Remove a real realm role, force no logout and wait for the queued refresh.
    const mappings = admin + "/users/" + id + "/role-mappings/realm";
    const roles = await (await api.get(mappings, { headers })).json();
    const data = roles.filter((r) => r.name === "merchant");
    assert.equal(data.length, 1);
    const began = Date.now();
    assert.equal((await api.delete(mappings, { headers, data })).status(), 204);
    try {
      while ((await status(sibling)) === 200) {
        assert.ok(
          Date.now() - began < 60000,
          "Role change exceeded the budget",
        );
        await sleep(200);
      }
      metrics.roleChangeMs = Date.now() - began;
      assert.ok(metrics.roleChangeMs <= 60000);
      assert.ok([401, 403].includes(await status(sibling)));
      console.log(
        "Changed realm permissions revoked the old session in",
        metrics.roleChangeMs,
        "ms",
      );
    } finally {
      assert.equal((await api.post(mappings, { headers, data })).status(), 204);
    }
    control("stop-one", "queue");
    paused = true;
    const loginStart = Date.now();
    const customer = await login(browser, "olive");
    const lastOk = Date.now();
    while ((await status(customer)) === 200) {
      if (Date.now() - lastOk > 62000)
        throw Error("Session exceeded its freshness budget");
      await sleep(400);
    }
    metrics.staleDeniedMs = Date.now() - lastOk;
    assert.ok(
      metrics.staleDeniedMs <= 61000 && Date.now() - loginStart >= 58000,
    );
    console.log(
      "Stopped queue, stale web access denied in",
      metrics.staleDeniedMs,
      "ms",
    );
  }
  fs.mkdirSync("target/evidence", { recursive: true });
  fs.writeFileSync("target/evidence/access.json", JSON.stringify(metrics));
} finally {
  if (paused) control("up");
  await browser.close();
}
