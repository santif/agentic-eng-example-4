// Use the isolated login keys only. Never shorten clocks for unrelated accounts.
import { login, launch, base, env } from "./harness.mjs";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
const b = await launch();
const redis = (...args) =>
  execFileSync(
    "docker",
    [
      "compose",
      "exec",
      "-T",
      "redis",
      "sh",
      "-c",
      'read -r REDISCLI_AUTH; export REDISCLI_AUTH; exec redis-cli --raw "$@"',
      "_",
      ...args,
    ],
    { input: env.CACHE_SECRET + "\n", encoding: "utf8" },
  ).trim();
try {
  for (const mode of ["idle", "absolute"]) {
    const p = await login(b, "robin");
    const key =
      "login:" + (await p.locator("body").getAttribute("data-handle"));
    const pending = p.waitForEvent("websocket");
    await p.reload();
    const socket = await pending;
    await p.locator("#sync.online").waitFor();
    const ttl = Number(redis("TTL", key));
    assert.ok(ttl > 1790 && ttl <= 1800);
    const closed = socket.waitForEvent("close", { timeout: 5000 });
    if (mode === "idle") {
      assert.equal(redis("PEXPIRE", key, "1800"), "1");
      await p.locator("#sync").click();
      await p.waitForTimeout(350);
      assert.ok(Number(redis("PTTL", key)) < 1800);
    } else {
      assert.equal(
        redis(
          "EVAL",
          "local u=cjson.decode(redis.call('GET',KEYS[1])) u.created=u.created-28800000 return redis.call('SET',KEYS[1],cjson.encode(u),'KEEPTTL')",
          "1",
          key,
        ),
        "OK",
      );
    }
    await closed;
    const r = await p.request.get(base + "/live", {
      headers: { accept: "application/json" },
    });
    assert.ok([401, 403].includes(r.status()));
    await p.context().close();
    console.log(
      mode,
      "session expiration denied access and closed the active socket",
    );
  }
  const ctx = await b.newContext({ ignoreHTTPSErrors: true });
  const api = ctx.request;
  for (const [user, client] of [
    ["mira", "shop-test"],
    ["olive", "shop-wrong-audience"],
    ["olive", "shop-test"],
  ]) {
    const token = await api.post(
      "https://127.0.0.1:19444/realms/shop/protocol/openid-connect/token",
      {
        form: {
          grant_type: "password",
          client_id: client,
          client_secret: env.TEST_SECRET,
          username: user,
          password: env.DEMO_SECRET,
        },
      },
    );
    assert.equal(token.status(), 200);
    const { access_token } = await token.json();
    const claims = JSON.parse(
      Buffer.from(access_token.split(".")[1], "base64url").toString(),
    );
    const status = async () =>
      (
        await api.get(base + "/api/shop", {
          headers: {
            accept: "application/json",
            authorization: "Bearer " + access_token,
          },
        })
      ).status();
    if (user === "mira" || client !== "shop-test") {
      assert.equal(await status(), 401);
    } else {
      assert.equal(await status(), 200);
      assert.equal(
        redis("SET", "revoked:" + claims.sid, "1", "EX", "180"),
        "OK",
      );
      assert.equal(await status(), 401);
    }
  }
  console.log(
    "Non-customer, wrong-audience and matching revocation checks passed",
  );
} finally {
  await b.close();
}
