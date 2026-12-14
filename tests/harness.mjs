import { chromium } from "playwright";
import assert from "node:assert/strict";
import fs from "node:fs";
export const base = "https://localhost:19443";
export const env = Object.fromEntries(
  fs
    .readFileSync(".env", "utf8")
    .trim()
    .split("\n")
    .map((l) => l.split("=")),
);
export const launch = () => chromium.launch({ headless: true });
export async function login(browser, user, width = 1280) {
  const ctx = await browser.newContext({
    ignoreHTTPSErrors: true,
    viewport: { width, height: 920 },
  });
  const p = await ctx.newPage();
  p.setDefaultTimeout(12000);
  p.on("pageerror", (e) => console.error("Browser error", e.message));
  p.on("response", (r) => {
    if (r.status() >= 400)
      console.log(user, r.status(), new URL(r.url()).pathname);
  });
  await p.goto(base);
  await p.getByRole("link", { name: "Sign in to the market" }).click();
  await p.locator("#username").fill(user);
  await p.locator("#password").fill(env.DEMO_SECRET);
  await p.locator("#kc-login").click();
  await p.locator("body[data-handle]").waitFor();
  await p.locator("#sync.online").waitFor();
  assert.equal(
    await p.evaluate(() => document.body.scrollWidth <= innerWidth),
    true,
  );
  return p;
}
