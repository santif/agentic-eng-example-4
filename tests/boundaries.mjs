// Exercise denial at the HTTP guard, WebSocket ingress and application layers separately.
import { launch, login, base, env } from "./harness.mjs";
import { WebSocket } from "ws";
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import fs from "node:fs";
const browser = await launch();
const codes = JSON.parse(fs.readFileSync("contracts/refusals.json"));
function deniedSocket(cookie, origin) {
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(
      "wss://localhost:19443/app/" + env.REVERB_APP_KEY + "?protocol=7",
      {
        ca: fs.readFileSync(".local/tls.pem"),
        origin,
        headers: { cookie },
        handshakeTimeout: 3000,
      },
    );
    socket.on("open", () => {
      socket.close();
      reject(Error("Unexpected admission"));
    });
    socket.on("error", reject);
    socket.on("unexpected-response", (_, r) => {
      r.resume();
      resolve(r.statusCode);
    });
  });
}
try {
  const ctx = await browser.newContext({ ignoreHTTPSErrors: true });
  const page = await ctx.newPage();
  await page.goto(base);
  const session = async () =>
    (await ctx.cookies(base)).find((c) => c.name === "shop_session");
  await page.getByRole("link", { name: "Sign in to the market" }).click();
  const initial = await session();
  assert.ok(initial?.secure && initial.httpOnly);
  await page.locator("#username").fill("sage");
  await page.locator("#password").fill(env.DEMO_SECRET);
  await page.locator("#kc-login").click();
  await page.locator("#sync.online").waitFor();
  const after = await session();
  assert.ok(after.secure && after.httpOnly && after.value !== initial.value);
  const stale = await browser.newContext({ ignoreHTTPSErrors: true });
  await stale.addCookies([initial]);
  const status = async (req) =>
    (
      await req.get(base + "/live", { headers: { accept: "application/json" } })
    ).status();
  assert.ok([401, 403].includes(await status(stale.request)));
  const cookie = "shop_session=" + after.value;
  assert.equal(await deniedSocket("", base), 403);
  assert.equal(await deniedSocket(cookie, "https://127.0.0.1:19444"), 403);
  const sibling = await ctx.newPage();
  await sibling.goto(base);
  await sibling.locator("#sync.online").waitFor();
  const other = await login(browser, "sage");
  const handle = await page.locator("body").getAttribute("data-handle");
  assert.equal(
    await sibling.locator("body").getAttribute("data-handle"),
    handle,
  );
  assert.notEqual(
    await other.locator("body").getAttribute("data-handle"),
    handle,
  );
  assert.equal(
    (await page.request.get(base + "/?role=merchant")).status(),
    403,
  );
  const csrf = await page
    .locator("meta[name=csrf-token]")
    .getAttribute("content");
  const post = async (data, key, expected) => {
    const r = await page.request.post(base + "/command", {
      headers: {
        "idempotency-key": key,
        "x-csrf-token": csrf,
        accept: "application/json",
      },
      data,
    });
    const result = await r.json();
    assert.equal(r.status(), expected);
    if (expected !== 200)
      assert.ok(codes[String(expected)].includes(result.error));
    return result;
  };
  const key = randomUUID();
  const version = Number(
    await page.locator("#checkout input[name=version]").inputValue(),
  );
  const cmd = {
    action: "set",
    product: "grapes",
    version,
    quantity: "0450.00",
  };
  const saved = await post(cmd, key, 200);
  assert.equal(
    (await post({ ...cmd, quantity: 451 }, key, 409)).error,
    "key_reused",
  );
  assert.equal(
    (await post({ ...cmd, quantity: "450.1" }, randomUUID(), 422)).error,
    "invalid_input",
  );
  assert.equal(
    (
      await post(
        { action: "claim", order: "none", version: 0 },
        randomUUID(),
        403,
      )
    ).error,
    "forbidden",
  );
  const refreshed = await post(
    { action: "refresh", version: version + 1 },
    key,
    200,
  );
  assert.notEqual(saved.id, refreshed.id);
  assert.deepEqual(await post({ ...cmd, quantity: 450 }, key, 200), saved);
  await post({ ...cmd, version: version + 2, quantity: 0 }, randomUUID(), 200);
  await page.getByRole("button", { name: /Sign out/ }).click();
  await page.getByRole("link", { name: "Sign in to the market" }).waitFor();
  assert.ok([401, 403].includes(await status(sibling.request)));
  assert.equal(await deniedSocket(cookie, base), 403);
  assert.equal(await status(other.request), 200);
  const mismatch = await stale.request.get(
    base + "/callback?state=wrong&code=unused",
  );
  assert.equal(mismatch.status(), 403);
  console.log(
    "Login rotation, two tabs, handshake denial, role isolation and operation-scoped replay passed",
  );
} finally {
  await browser.close();
}
