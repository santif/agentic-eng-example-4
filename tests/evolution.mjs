import AxeBuilder from "@axe-core/playwright";
import { launch, login, base } from "./harness.mjs";
import assert from "node:assert/strict";
import fs from "node:fs";
const browser = await launch();
const latency = [];
const wait = async (p, sel, text) =>
  p.locator(sel).filter({ hasText: text }).first().waitFor();
async function send(p, form, button) {
  const response = p.waitForResponse((r) => r.url() === base + "/command");
  await (button ?? form.locator("button").first()).click();
  const result = await response;
  assert.equal(result.status(), 200, await result.text());
  return result.json();
}
try {
  const [mira, alex, olive, finn, sage] = await Promise.all(
    ["mira", "alex", "olive", "finn", "sage"].map((name) =>
      login(browser, name),
    ),
  );
  await alex.goto(base + "/?role=merchant");
  await alex.locator("#sync.online").waitFor();
  const draft = alex.locator("#product-grapes input[name=price]");
  await draft.fill("4.71");
  const position = await draft.evaluate((el) => {
    el.setSelectionRange(1, 3);
    return window.scrollY;
  });
  const update = async (price) => {
    const f = mira.locator("#product-grapes");
    const version = await f.getAttribute("data-version");
    await f.locator("[name=price]").fill(price);
    const result = await send(mira, f);
    await Promise.all(
      [olive, sage].map((p) => wait(p, "#card-grapes", "$" + price)),
    );
    latency.push(Date.now() - result.at);
    await mira
      .locator('#product-grapes[data-version="' + (Number(version) + 1) + '"]')
      .waitFor();
  };
  await update("4.55");
  await alex.locator(".conflict").waitFor();
  assert.equal(await draft.inputValue(), "4.71");
  assert.equal(
    await draft.evaluate((el) => el === document.activeElement),
    true,
  );
  assert.deepEqual(
    await draft.evaluate((el) => [
      el.selectionStart,
      el.selectionEnd,
      window.scrollY,
    ]),
    [1, 3, position],
  );
  await alex.screenshot({
    path: "target/evidence/conflict.png",
    fullPage: true,
  });
  const audit = await new AxeBuilder({ page: alex })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .analyze();
  assert.deepEqual(
    audit.violations.map((v) => v.id),
    [],
  );
  await alex.getByText("Load latest").click();
  await alex.locator(".conflict").waitFor({ state: "detached" });
  for (let i = 1; i <= 19; i++) await update(i % 2 === 1 ? "4.50" : "4.55");
  assert.equal(await draft.inputValue(), "4.50");
  const p95 = [...latency].sort((a, b) => a - b)[
    Math.ceil(latency.length * 0.95) - 1
  ];
  console.log(
    "20 catalogue updates across five sessions. Observed p95",
    p95,
    "ms",
  );
  fs.mkdirSync("target/evidence", { recursive: true });
  fs.writeFileSync(
    "target/evidence/latency.json",
    JSON.stringify({ samples: latency, p95 }),
  );
  assert.ok(p95 <= 1000);
  await olive.locator("#search").fill("grape");
  assert.equal(await olive.locator(".card:visible").count(), 1);
  await olive.locator("#add-grapes input[name=quantity]").fill("750");
  await send(olive, olive.locator("#add-grapes"));
  await wait(olive, "#basket-grapes", "$3.54");
  await olive.locator("#checkout input[name=advance]").check();
  await olive.locator("#checkout button").click();
  await olive.waitForURL("**/?role=customer&tab=orders");
  const id = (
    await olive.locator('article[id^="order-"]').first().getAttribute("id")
  ).slice(6);
  const task = finn.locator("#task-" + id);
  await send(finn, task, task.getByRole("button", { name: "Claim order" }));
  const form = task.locator(".measure");
  await form.locator("[name=quantity]").fill("787");
  await send(finn, form);
  await wait(finn, "#task-" + id, "Packed 787");
  await send(finn, task, task.getByRole("button", { name: "Finish picking" }));
  await wait(olive, "#order-" + id, "Ready for pickup");
  assert.match(await olive.locator("#order-" + id).innerText(), /\$3\.54/);
  assert.equal(await olive.locator("#order-" + id + " .decision").count(), 0);
  await olive.goto(base + "/?role=customer");
  await olive.locator("#sync.online").waitFor();
  await olive.locator("#add-grapes input[name=quantity]").fill("750");
  await send(olive, olive.locator("#add-grapes"));
  await wait(olive, "#basket-grapes", "$3.54");
  assert.equal(
    await olive.locator("#checkout input[name=advance]").isChecked(),
    false,
  );
  await olive.locator("#checkout input[name=advance]").check();
  await olive.locator("#checkout button").click();
  await olive.waitForURL("**/?role=customer&tab=orders");
  const nextId = (
    await olive.locator('article[id^="order-"]').first().getAttribute("id")
  ).slice(6);
  assert.notEqual(id, nextId);
  const next = finn.locator("#task-" + nextId);
  await send(finn, next, next.getByRole("button", { name: "Claim order" }));
  await next.locator(".measure [name=quantity]").fill("788");
  await send(finn, next.locator(".measure"));
  await wait(olive, "#order-" + nextId, "Approve 788 g");
  await wait(olive, "#order-" + nextId + " .decision", "$0.00");
  await olive
    .locator("#order-" + nextId)
    .getByRole("button", { name: "Decline" })
    .click();
  await wait(finn, "#task-" + nextId, "Declined");
  await send(finn, next, next.getByRole("button", { name: "Finish picking" }));
  await wait(olive, "#order-" + nextId, "Unfulfilled");
  await wait(olive, "#order-" + nextId + " .sum", "$0.00");
  console.log("788 g required exact consent, decline and omission passed");
  console.log(
    "Conflict, draft preservation, search and advance consent passed",
  );
} finally {
  await browser.close();
}
