// Interrupt the actual broadcast server. Each tab must resubscribe and re-read
// its authorized snapshot without a reload, navigation or user interaction.
import { launch, login } from "./harness.mjs";
import { execFileSync } from "node:child_process";
import assert from "node:assert/strict";
import fs from "node:fs";

const control = (...args) =>
  execFileSync("infra/control", args, { stdio: "pipe" });
const browser = await launch();
const samples = [];
let stopped = false;
try {
  const pages = await Promise.all(
    ["mira", "finn", "robin", "olive", "sage"].map((name) =>
      login(browser, name),
    ),
  );
  const original = await Promise.all(
    pages.map((p) => p.locator("body").getAttribute("data-handle")),
  );
  for (let i = 0; i < 4; i++) {
    control("stop-one", "reverb");
    stopped = true;
    await Promise.all(
      pages.map((p) => p.locator("#sync:not(.online)").waitFor()),
    );
    const start = Date.now();
    control("start-one", "reverb");
    stopped = false;
    const times = await Promise.all(
      pages.map(async (p, index) => {
        await p.locator("#sync.online").waitFor();
        const main = p.locator("#main");
        while (Number(await main.getAttribute("data-now")) < start) {
          assert.ok(
            Date.now() - start < 12000,
            "No current server snapshot after resubscription",
          );
          await p.waitForTimeout(25);
        }
        assert.equal(
          await p.locator("body").getAttribute("data-handle"),
          original[index],
        );
        return Date.now() - start;
      }),
    );
    samples.push(...times);
  }
  const p95 = [...samples].sort((a, b) => a - b)[
    Math.ceil(samples.length * 0.95) - 1
  ];
  fs.mkdirSync("target/evidence", { recursive: true });
  fs.writeFileSync(
    "target/evidence/reconnect.json",
    JSON.stringify({ samples, p95 }),
  );
  console.log(
    "Four Reverb restarts, five sessions, authorized refresh p95",
    p95,
    "ms",
  );
  assert.ok(p95 <= 3000);
} finally {
  await browser.close();
  if (stopped) control("start-one", "reverb");
}
