import { login, launch, base, env } from "./harness.mjs";
import assert from "node:assert/strict";
import fs from "node:fs";
import { randomUUID } from "node:crypto";
import AxeBuilder from "@axe-core/playwright";
import Ajv from "ajv/dist/2020.js";

const ajv = new Ajv({ strict: false });
const openapi = JSON.parse(fs.readFileSync("contracts/openapi.json"));
const validShop = ajv.compile(
  openapi.paths["/shop"].get.responses[200].content["application/json"].schema,
);
const validCommand = ajv.compile(
  openapi.paths["/commands"].post.requestBody.content["application/json"]
    .schema,
);
const b = await launch();
const metrics = {};
const out = "target/evidence";
fs.mkdirSync(out, { recursive: true });
async function api(p, user) {
  const r = await p.request.post(
    "https://127.0.0.1:19444/realms/shop/protocol/openid-connect/token",
    {
      form: {
        client_id: "shop-test",
        client_secret: env.TEST_SECRET,
        grant_type: "password",
        username: user,
        password: env.DEMO_SECRET,
      },
    },
  );
  assert.equal(r.status(), 200);
  const t = (await r.json()).access_token;
  const headers = { authorization: "Bearer " + t, accept: "application/json" };
  return {
    read: async () => {
      const r = await p.request.get(base + "/api/shop", { headers });
      assert.equal(r.status(), 200);
      const data = await r.json();
      assert.ok(validShop(data), JSON.stringify(validShop.errors));
      return data;
    },
    write: async (data, key = randomUUID(), status = 200) => {
      assert.ok(validCommand(data), JSON.stringify(validCommand.errors));
      const r = await p.request.post(base + "/api/commands", {
        headers: { ...headers, "Idempotency-Key": key },
        data,
      });
      assert.equal(r.status(), status, await r.text());
      const result = await r.json();
      const response = ajv.compile(
        openapi.paths["/commands"].post.responses[status].content[
          "application/json"
        ].schema,
      );
      assert.ok(response(result), JSON.stringify(response.errors));
      return result;
    },
  };
}
async function submit(p, button) {
  const response = p.waitForResponse((r) => r.url() === base + "/command");
  await button.click();
  const reply = await response;
  assert.equal(reply.status(), 200, await reply.text());
  return reply.json();
}
async function capture(p, name) {
  await p.screenshot({ path: out + "/" + name + ".png", fullPage: true });
  const axe = await new AxeBuilder({ page: p })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .analyze();
  const problems = axe.violations.map((v) => [
    v.id,
    v.nodes.map((n) => n.target),
  ]);
  if (problems.length)
    console.log("Accessibility issues", name, JSON.stringify(problems));
  metrics[name + "Axe"] = problems;
}
async function until(p, selector, text) {
  await p.locator(selector).filter({ hasText: text }).first().waitFor();
}
try {
  const [shop, mira, finn, robin, sage] = await Promise.all(
    [
      ["olive", 390],
      ["mira", 1366],
      ["finn", 900],
      ["robin", 1080],
      ["sage", 1440],
    ].map(([u, w]) => login(b, u, w)),
  );
  console.log("Five protected sessions are live");
  const buyer = await api(shop, "olive"),
    stranger = await api(sage, "sage");
  const invalid = await shop.request.get(base + "/api/shop", {
    headers: { accept: "application/json" },
  });
  assert.equal(invalid.status(), 401);
  const csrf = await shop.request.post(base + "/command", {
    data: { action: "place" },
    headers: { accept: "application/json" },
  });
  assert.equal(csrf.status(), 403);
  const otherHandle = await sage.locator("body").getAttribute("data-handle");
  const token = await shop
    .locator("meta[name=csrf-token]")
    .getAttribute("content");
  const denied = await shop.request.post(base + "/broadcasting/auth", {
    headers: { "x-csrf-token": token, accept: "application/json" },
    form: {
      channel_name: "presence-session." + otherHandle,
      socket_id: "12.34",
    },
  });
  assert.equal(denied.status(), 403);
  const before = await buyer.read();
  const set = {
    action: "set",
    product: "grapes",
    quantity: "450",
    version: before.version,
  };
  const key = randomUUID();
  const first = await buyer.write(set, key);
  assert.ok(!("revision" in before) && !("revision" in first));
  assert.equal(await shop.locator("main[data-revision]").count(), 0);
  assert.deepEqual(await buyer.write({ ...set, quantity: 450 }, key), first);
  await buyer.write({ ...set, quantity: 451 }, key, 409);
  console.log("Guards, CSRF, channel isolation and decimal replay passed");
  await shop.locator("#basket-grapes").waitFor();
  const editor = mira.locator("#product-grapes");
  const original = await editor.locator("[name=price]").inputValue();
  assert.match(original, /^\d+\.\d{2}$/);
  const next = original === "4.50" ? "4.80" : "4.50";
  await editor.locator("[name=price]").fill(next);
  const edit = await submit(mira, editor.locator("button"));
  await shop.locator("#basket-grapes .warning").waitFor();
  metrics.priceMs = Date.now() - edit.at;
  await shop.screenshot({ path: out + "/changed-price.png", fullPage: true });
  await buyer.write(
    { action: "place", version: (await buyer.read()).version },
    randomUUID(),
    409,
  );
  await editor.locator("[name=price]").fill("4.50");
  await submit(mira, editor.locator("button"));
  await until(shop, "#card-grapes", "$4.50");
  const grapes = shop.locator("#add-grapes");
  await grapes.locator("[name=quantity]").fill("750");
  await submit(shop, grapes.locator("button"));
  await until(shop, "#basket-grapes", "$3.38");
  await submit(shop, shop.locator("#add-avocado button"));
  await until(shop, "#basket .sum", "$5.38");
  assert.ok(
    await shop
      .locator("#basket-avocado .amount span")
      .evaluate(
        (el) => el.offsetHeight < parseFloat(getComputedStyle(el).fontSize) * 2,
      ),
  );
  await capture(shop, "mobile");
  await capture(sage, "store");
  await capture(mira, "catalogue");
  await shop.locator("#checkout button").click();
  await shop.waitForURL("**/?role=customer&tab=orders");
  const placed = (await buyer.read()).orders[0];
  const id = placed.id;
  const selector = "#task-" + id;
  await shop.locator("#order-" + id).waitFor();
  await Promise.all([finn, robin].map((p) => p.locator(selector).waitFor()));
  metrics.queueMs = Date.now() - placed.placed;
  const claims = await Promise.all(
    [finn, robin].map(async (p) => {
      const form = p.locator(selector + " form").first();
      const data = await form.evaluate((f) =>
        Object.fromEntries(new FormData(f)),
      );
      assert.equal(data.action, "claim");
      return () =>
        p.request.post(base + "/command", {
          form: data,
          headers: {
            accept: "application/json",
            "idempotency-key": randomUUID(),
          },
        });
    }),
  );
  const replies = await Promise.all(claims.map((send) => send()));
  const attempts = replies.map((r) => r.status());
  assert.deepEqual([...attempts].sort(), [200, 409]);
  const picker = attempts[0] === 200 ? finn : robin;
  const other = picker === finn ? robin : finn;
  const task = picker.locator(selector);
  await until(other, selector, "Claimed");
  const weigh = task.locator('[id$="-grapes"].measure');
  const grams = weigh.locator("[name=quantity]");
  await grams.fill("674");
  await submit(picker, task.locator('[id$="-avocado"].measure button'));
  await until(picker, selector, "Packed 1");
  assert.equal(await grams.inputValue(), "674");
  assert.equal(await task.locator(".conflict").count(), 0);
  const refusal = picker.waitForResponse((r) => r.url() === base + "/command");
  await weigh.locator("button").press("Enter");
  assert.equal((await refusal).status(), 409);
  await picker.getByText(/That pack is below/).waitFor();
  await picker.waitForFunction(
    () => document.activeElement?.name === "quantity",
  );
  await grams.fill("810");
  // Lose the customer connection before the proposal exists. The reconnect must fetch it.
  if (process.env.PILOT === "on") {
    await shop.context().setOffline(true);
    await shop.locator("#sync:not(.online)").waitFor({ timeout: 1500 });
  }
  const asked = await submit(picker, weigh.locator("button"));
  if (process.env.PILOT === "on") {
    await until(picker, selector, "Waiting");
    await shop.context().setOffline(false);
    await shop.locator("#sync").click();
  }
  await shop.locator(".decision").first().waitFor();
  metrics.proposalMs = Date.now() - asked.at;
  assert.match(await shop.locator("#order-" + id).innerText(), /\$5\.65/);
  assert.ok(!(await stranger.read()).orders.some((o) => o.id === id));
  await stranger.write(
    { action: "answer", order: id, line: "grapes", version: 1, approve: true },
    randomUUID(),
    404,
  );
  await capture(shop, "decision");
  await until(picker, selector, "1 remaining");
  assert.ok(
    await task.getByRole("button", { name: "Finish picking" }).isDisabled(),
  );
  await capture(picker, "picking");
  if (process.env.PILOT === "on") await shop.waitForTimeout(1800);
  const approved = await submit(
    shop,
    shop.getByRole("button", { name: "Approve 810 g" }).first(),
  );
  await until(picker, selector, "Approved");
  metrics.approvalMs = Date.now() - approved.at;
  await until(shop, "#order-" + id + " .sum", "$5.65");
  await submit(
    picker,
    task.getByRole("button", { name: "Pack approved weight" }),
  );
  await until(picker, selector, "Packed 810");
  const submitted = await submit(
    picker,
    task.getByRole("button", { name: "Finish picking" }),
  );
  await until(shop, "#order-" + id, "Ready for pickup");
  metrics.finalMs = Date.now() - submitted.at;
  await task.waitFor({ state: "detached" });
  assert.equal(
    (await buyer.read()).orders.find((o) => o.id === id).total,
    "5.65",
  );
  const restored = Date.now();
  await shop.context().setOffline(true);
  await shop.context().setOffline(false);
  await shop.reload();
  await shop.locator("#sync.online").waitFor();
  metrics.reconnectMs = Date.now() - restored;
  await capture(shop, "receipt");
  // The second tab does not navigate on logout. Only the server can close its idle socket.
  const observer = await shop.context().newPage();
  const socketRequest = observer.waitForEvent("websocket");
  await observer.goto(base);
  const socket = await socketRequest;
  await observer.locator("#sync.online").waitFor();
  const closed = socket
    .waitForEvent("close", { timeout: 4000 })
    .then(() => Date.now());
  const logoutStart = Date.now();
  const loggedOut = shop.waitForResponse((r) => r.url() === base + "/logout");
  await shop.getByRole("button", { name: /Sign out/ }).click();
  await loggedOut;
  metrics.signoutMs = (await closed) - logoutStart;
  assert.ok(metrics.signoutMs < 1000);
  await shop.waitForURL(base + "/");
  await observer.getByText(/Your session ended/).waitFor({ timeout: 2500 });
  assert.ok(
    [401, 403].includes(
      (
        await shop.request.get(base + "/live", {
          headers: { accept: "application/json" },
        })
      ).status(),
    ),
  );
  assert.equal((await sage.request.get(base + "/live")).status(), 200);
  assert.ok(
    Object.entries(metrics)
      .filter(([k]) => k.endsWith("Axe"))
      .every(([, v]) => v.length === 0),
    "Accessibility violations",
  );
  console.log("Journey passed", metrics);
} catch (error) {
  for (const ctx of b.contexts())
    for (const p of ctx.pages()) {
      const role = await p
        .locator("body")
        .getAttribute("data-role")
        .catch(() => null);
      if (role)
        await p
          .screenshot({
            path: out + "/failure-" + role + ".png",
            fullPage: true,
          })
          .catch(() => {});
    }
  throw error;
} finally {
  fs.writeFileSync(
    out +
      "/metrics-" +
      (process.env.PILOT === "on" ? "pilot" : "baseline") +
      ".json",
    JSON.stringify(metrics, null, 2),
  );
  await b.close();
}
