// Compare direct reconciliation with the fail-closed queue outage exercise.
import { login, launch, base } from "./harness.mjs";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
const control = (...args) =>
  execFileSync("infra/control", args, { stdio: "pipe" });
const browser = await launch();
let stopped = false;
try {
  control("stop-one", "queue");
  stopped = true;
  const p = await login(browser, "robin");
  const status = async () =>
    (
      await p.request.get(base + "/live", {
        headers: { accept: "application/json" },
      })
    ).status();
  const start = Date.now();
  await p.waitForTimeout(23000);
  const check = Date.now();
  execFileSync("infra/run", ["sessions:reconcile"], {
    env: { ...process.env, RECONCILE: "inline" },
    stdio: "pipe",
  });
  const inlineMs = Date.now() - check;
  await p.waitForTimeout(Math.max(0, 62000 - (Date.now() - start)));
  assert.equal(await status(), 200);
  const validMs = Date.now() - start;
  await p.getByRole("button", { name: /Sign out/ }).click();
  await p.getByRole("link", { name: "Sign in to the market" }).waitFor();
  assert.ok([401, 403].includes(await status()));
  control("up");
  stopped = false;
  await p.waitForTimeout(2500);
  assert.ok([401, 403].includes(await status()));
  fs.mkdirSync("target/evidence", { recursive: true });
  fs.writeFileSync(
    "target/evidence/inline.json",
    JSON.stringify({ inlineMs, validMs }),
  );
  console.log(
    "Inline check kept access current across the queue outage. Delayed work preserved logout.",
  );
} finally {
  if (stopped) control("up");
  await browser.close();
}
