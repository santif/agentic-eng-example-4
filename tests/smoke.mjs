import { login, launch, base, env } from "./harness.mjs";
import assert from "node:assert/strict";
const browser = await launch();
try {
  const p = await login(browser, "alex");
  for (const role of ["merchant", "picker", "customer"]) {
    await p.goto(base + "/?role=" + role);
    await p.locator("#sync.online").waitFor();
    assert.equal(await p.locator("body").getAttribute("data-role"), role);
  }
  const grant = await p.request.post(
    "https://127.0.0.1:19444/realms/shop/protocol/openid-connect/token",
    {
      form: {
        client_id: "shop-test",
        client_secret: env.TEST_SECRET,
        grant_type: "password",
        username: "olive",
        password: env.DEMO_SECRET,
      },
    },
  );
  assert.equal(grant.status(), 200);
  const token = (await grant.json()).access_token;
  const r = await p.request.get(base + "/api/shop", {
    headers: { authorization: "Bearer " + token, accept: "application/json" },
  });
  assert.equal(r.status(), 200);
  const state = await r.json();
  assert.ok(state.offers.grapes);
  assert.equal(
    await p
      .locator("input[name=version]")
      .first()
      .evaluate((el) => Number.isFinite(Number(el.value))),
    true,
  );
  await p.getByRole("button", { name: /Sign out/ }).click();
  await p.waitForURL(base + "/");
  await p.getByRole("link", { name: "Sign in to the market" }).waitFor();
  console.log(
    "Three workspaces, protected sockets, token API and logout passed",
  );
} finally {
  await browser.close();
}
