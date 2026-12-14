// Browser evidence complements the human keyboard and assistive technology review.
import { launch, login, base } from "./harness.mjs";
import assert from "node:assert/strict";
import fs from "node:fs";
const browser = await launch();
try {
  const page = await login(browser, "mira", 1200);
  const customer = await login(browser, "olive", 360);
  for (const [path, status] of [
    ["/?role=picker", 403],
    ["/missing", 404],
  ]) {
    const result = await customer.request.get(base + path);
    assert.equal(result.status(), status);
    assert.match(await result.text(), /Return to The Shop/);
  }
  await page.emulateMedia({ reducedMotion: "reduce" });
  await customer.emulateMedia({ reducedMotion: "reduce" });
  assert.equal(
    await page
      .locator("#sync")
      .evaluate((el) => getComputedStyle(el).transitionDuration),
    "0s",
  );
  const name = "Orchard " + "a".repeat(71);
  const create = page.locator("#create");
  await page.locator(".create summary").focus();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Tab");
  assert.ok(
    await create
      .locator("[name=name]")
      .evaluate((el) => el === document.activeElement),
  );
  await create.locator("[name=name]").fill(name);
  await create.locator("[name=price]").fill("3.25");
  await create.locator("[name=published]").selectOption("true");
  const resp = page.waitForResponse((r) => r.url() === base + "/command");
  await create.getByRole("button", { name: "Create" }).press("Enter");
  const result = await resp;
  assert.equal(result.status(), 200);
  const id = (await result.json()).id;
  await customer.locator("#card-" + id).waitFor();
  const search = customer.locator("#search");
  await search.fill("does not exist");
  await customer.locator("#empty-search").waitFor();
  await search.fill("orchard");
  assert.match(await customer.locator("main").ariaSnapshot(), /Orchard/);
  fs.mkdirSync("target/evidence", { recursive: true });
  for (const [p, role] of [
    [customer, "shopper"],
    [page, "editor"],
  ]) {
    await p.setViewportSize({ width: 360, height: 800 });
    assert.ok(
      await p.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      role + " overflow",
    );
    await p.screenshot({
      path: "target/evidence/narrow-" + role + ".png",
      fullPage: true,
    });
  }
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.evaluate(() => (document.body.style.zoom = "200%"));
  assert.ok(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= innerWidth,
    ),
    "zoom overflow",
  );
  const editor = page.locator("#product-" + id);
  await editor.locator("[name=published]").selectOption("false");
  const saved = page.waitForResponse((r) => r.url() === base + "/command");
  await editor.getByRole("button", { name: "Save" }).press("Enter");
  assert.equal((await saved).status(), 200);
  await customer.locator("#card-" + id).waitFor({ state: "detached" });
  console.log(
    "Keyboard creation, long names, narrow screens, reduced motion setting, zoom and withdrawal passed",
  );
} finally {
  await browser.close();
}
