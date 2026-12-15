// Local fault injection. Run against the dedicated example stack only.
import { login, launch, base, env } from "./harness.mjs";
import { spawnSync, execFileSync, execFile } from "node:child_process";
import { promisify } from "node:util";
import { randomUUID } from "node:crypto";
import assert from "node:assert/strict";
import fs from "node:fs";
import Ajv from "ajv/dist/2020.js";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const b = await launch();
const pilot = process.env.PILOT === "on";
const metrics = { pilot };
function db(which, sql) {
  const role = which === "framework" ? "web" : which;
  return execFileSync(
    "psql",
    [
      "-qAtX",
      "-v",
      "ON_ERROR_STOP=1",
      "-h",
      "127.0.0.1",
      "-p",
      "19432",
      "-U",
      role,
      "-d",
      role === "web" ? "framework" : "shop",
      "-c",
      sql,
    ],
    {
      encoding: "utf8",
      env: { ...process.env, PGPASSWORD: env[role.toUpperCase() + "_SECRET"] },
    },
  ).trim();
}
function control(...args) {
  execFileSync("infra/control", args, { stdio: "pipe" });
}
function inspect() {
  return execFileSync("infra/run", ["delivery:inspect"], { encoding: "utf8" });
}
function crash(vars, status) {
  const child = spawnSync("infra/run", ["delivery:work"], {
    timeout: 20000,
    env: { ...process.env, ...vars },
    encoding: "utf8",
  });
  assert.equal(
    child.status,
    status,
    "Expected the delivery worker to stop at the injected fault",
  );
}
async function waitFor(predicate, desc, ms = 20000) {
  const start = Date.now();
  while (!(await predicate())) {
    if (Date.now() - start > ms) throw Error("Timed out waiting for " + desc);
    await sleep(140);
  }
}
async function act(page, body, expected = 200) {
  const r = await page.request.post(base + "/command", {
    data: body,
    headers: {
      "idempotency-key": randomUUID(),
      "x-csrf-token": await page
        .locator("meta[name=csrf-token]")
        .getAttribute("content"),
      accept: "application/json",
    },
  });
  assert.equal(r.status(), expected, await r.text());
  return r.json();
}
const eventCount = (name, id) =>
  Number(
    db(
      "sales",
      `select count(*) from outbox where envelope->'event'->>'kind'='${name}' and envelope->'event'->>'order'='${id}'`,
    ),
  );
function task(id) {
  const result = db(
    "fulfillment",
    `SELECT p.version, p.phase, l.pack_state, coalesce(l.reason,'')
    FROM preparations p LEFT JOIN preparation_lines l
      ON l.order_id=p.order_id AND l.product='grapes' WHERE p.order_id='${id}'`,
  );
  if (!result) return null;
  const [version, phase, pack, reason] = result.split("|");
  return { version: Number(version), done: phase === "done", pack, reason };
}
const observed = (id) =>
  db(
    "framework",
    `select status from workflow_runs where input::jsonb->>'order'='${id}' order by created_at desc limit 1`,
  );
async function shortage() {
  const [customer, a, buddy] = await Promise.all([
    login(b, "olive"),
    login(b, "finn"),
    login(b, "robin"),
  ]);
  let version = Number(
    await customer.locator("#checkout input[name=version]").inputValue(),
  );
  await act(customer, {
    action: "set",
    product: "avocado",
    quantity: 3,
    version: version++,
  });
  await act(customer, {
    action: "set",
    product: "grapes",
    quantity: 750,
    version: version++,
  });
  const { id } = await act(customer, { action: "place", version });
  assert.match(id, /^[a-f0-9-]{36}$/);
  const selector = "#task-" + id;
  await a.locator(selector).waitFor();
  const command = (page, action, extra = {}, expected = 200) =>
    act(
      page,
      { action, order: id, version: task(id).version, ...extra },
      expected,
    );
  await command(a, "claim");
  await command(a, "measure", { line: "avocado", quantity: 2 });
  await command(a, "release");
  await command(buddy, "claim");
  await buddy
    .locator(selector)
    .getByText("Packed 2", { exact: false })
    .waitFor();
  assert.equal(
    (await command(a, "measure", { line: "grapes", quantity: 735 }, 403)).error,
    "not_assigned",
  );
  assert.equal(
    (await command(a, "takeover", {}, 409)).error,
    "already_claimed",
  );
  db(
    "fulfillment",
    `update preparations set touched_at=0 where order_id='${id}'`,
  );
  await a.reload();
  const takeover = a.locator(selector);
  await takeover.getByText("Take over inactive order").click();
  await takeover.getByRole("button", { name: "Confirm takeover" }).click();
  await takeover.getByText("Assigned to you").waitFor();
  assert.equal(
    (await command(buddy, "measure", { line: "grapes", quantity: 735 }, 403))
      .error,
    "not_assigned",
  );
  await command(a, "measure", {
    line: "grapes",
    quantity: 0,
    reason: "Unavailable",
  });
  await command(a, "submit");
  await waitFor(() => task(id).done, "reassigned preparation");
  await customer.goto(base + "/?role=customer&tab=orders");
  const order = customer.locator("#order-" + id);
  await order.getByText("Ready for pickup").waitFor();
  assert.match(await order.innerText(), /Final amount\s+\$4\.00/);
  assert.match(await order.innerText(), /Omitted · Unavailable/);
  console.log(
    "Partial quantity, release, takeover, former picker denial and $4.00 settlement passed",
  );
}

const asserts = async () => {
  const [customer, p] = await Promise.all([login(b, "sage"), login(b, "finn")]);
  const version = Number(
    await customer.locator("#checkout input[name=version]").inputValue(),
  );
  await act(customer, {
    action: "set",
    product: "grapes",
    quantity: "750.0",
    version,
  });
  await waitFor(
    () =>
      db("sales", "select count(*) from outbox where published_at is null") ===
      "0",
    "outbox drain",
  );
  control("stop-one", "replica");
  control("stop-one", "worker");
  const { id } = await act(customer, { action: "place", version: version + 1 });
  assert.match(id, /^[a-f0-9-]{36}$/);
  assert.equal(task(id), null);
  const eventId = db(
    "sales",
    `select event_id from outbox where envelope->'event'->>'kind'='OrderPlaced' and envelope->'event'->>'order'='${id}'`,
  );
  assert.match(eventId, /^[a-f0-9-]{36}$/);
  crash({ STOP_AFTER_PUBLISH: eventId }, 75);
  assert.equal(eventCount("OrderPlaced", id), 1);
  assert.equal(
    db(
      "sales",
      `select published_at is null and lease is not null from outbox where event_id='${eventId}'`,
    ),
    "t",
  );
  const stalled = inspect();
  assert.match(stalled, /^sales \{.*"pending":\s*[1-9]/m);
  assert.match(stalled, /^fulfillment pending=[1-9]/m);
  const firstLease = db(
    "sales",
    `select lease from outbox where event_id='${eventId}'`,
  );
  crash({ STOP_BEFORE_ACK: eventId }, 76);
  assert.ok(task(id));
  assert.match(inspect(), /^fulfillment pending=\d+ unacked=[1-9]/m);
  control("up");
  control("replica");
  await waitFor(
    () =>
      db("sales", "select count(*) from outbox where published_at is null") ===
      "0",
    "relay lease recovery",
  );
  assert.equal(
    db(
      "fulfillment",
      `select count(*) from inbox where event_id='${db("sales", `select event_id from outbox where envelope->'event'->>'kind'='OrderPlaced' and envelope->'event'->>'order'='${id}'`)}'`,
    ),
    "1",
  );
  assert.equal(
    db(
      "sales",
      `select published_at is not null and lease is distinct from '${firstLease}'::uuid from outbox where event_id='${eventId}'`,
    ),
    "t",
  );
  await waitFor(
    () =>
      ["worker", "replica"].some((name) =>
        fs
          .readFileSync("target/" + name + ".log", "utf8")
          .split("\n")
          .some((line) => {
            if (!line.startsWith("{")) return false;
            const entry = JSON.parse(line);
            return (
              entry.subscription === "fulfillment" &&
              entry.event === eventId &&
              entry.attempt >= 2
            );
          }),
      ),
    "actual broker redelivery",
    30000,
  );
  const assignmentEffects = () =>
    db(
      "fulfillment",
      `select count(*) from outbox where envelope->>'cause'='${eventId}' and envelope->'event'->>'kind'='AssignmentChanged'`,
    );
  assert.equal(assignmentEffects(), "1");
  await p.locator("#task-" + id).waitFor();
  // Re-submit one failed subscription without replaying any other effect.
  const retryEnvelope = db(
    "sales",
    `select envelope from outbox where event_id='${eventId}'`,
  );
  db(
    "fulfillment",
    `insert into failures(consumer,event_id,envelope) values ('fulfillment','${eventId}','${retryEnvelope.replaceAll("'", "''")}'::jsonb)`,
  );
  execFileSync("infra/run", ["delivery:retry", "fulfillment", eventId]);
  for (const [table, expected] of [
    ["inbox", "1"],
    ["failures", "0"],
    ["retries", "1"],
  ]) {
    assert.equal(
      db(
        "fulfillment",
        `select count(*) from ${table} where consumer='fulfillment' and event_id='${eventId}'`,
      ),
      expected,
    );
  }
  assert.equal(assignmentEffects(), "1");
  const rejected = () =>
    Number(
      db(
        "fulfillment",
        "select count(*) from rejected_deliveries where consumer='fulfillment'",
      ),
    );
  const prior = rejected();
  execFileSync(
    "bash",
    [
      "-c",
      "source infra/env.sh test; cargo test --locked -p app --test delivery -- --ignored",
    ],
    { stdio: "pipe", timeout: 120000 },
  );
  await waitFor(() => rejected() === prior + 1, "isolated malformed payload");
  console.log(
    "Relay crash, subscriber crash, targeted replay and malformed delivery isolation passed",
  );
  async function doWork(action, fields = {}) {
    return act(p, { action, order: id, version: task(id).version, ...fields });
  }
  await doWork("claim");
  const pack = { line: "grapes", quantity: "810" };
  await doWork("measure", pack);
  await waitFor(
    () => eventCount("WeightProposalOpened", id) === 1,
    "consent request",
  );
  if (pilot) await waitFor(() => observed(id) === "waiting", "durable wait");
  await doWork("withdraw", { line: "grapes" });
  await waitFor(() => task(id).pack === "available", "withdrawal");
  if (pilot)
    await waitFor(() => observed(id) === "completed", "withdrawal wake");
  await doWork("measure", { ...pack, quantity: 820 });
  await waitFor(
    () => eventCount("WeightProposalOpened", id) === 2,
    "second request",
  );
  if (pilot)
    await waitFor(() => observed(id) === "waiting", "second durable wait");
  control("stop-one", "queue");
  control("stop-one", "scheduler");
  // Accelerate only this fixture's clock boundary, keeping the two stored representations consistent.
  db(
    "sales",
    `update proposals set deadline=1 where order_id='${id}' and product='grapes' and version=2`,
  );
  if (pilot) {
    // Advance the technical wake separately, then submit the signal before the worker restarts.
    db(
      "framework",
      `update workflow_steps set wake_at=clock_timestamp()-interval '1 second' where kind='wait' and run_id in (select id from workflow_runs where input::jsonb->>'order'='${id}' and input::jsonb->>'version'='2');
       update workflow_runs set wake_at=clock_timestamp()-interval '1 second' where input::jsonb->>'order'='${id}' and input::jsonb->>'version'='2'`,
    );
  }
  const late = await act(customer, {
    action: "answer",
    order: id,
    line: "grapes",
    version: 2,
    approve: true,
  });
  assert.equal(late.outcome, "Expired");
  await waitFor(() => task(id).reason === "Expired", "late approval refused");
  execFileSync("infra/run", ["sales:expire-proposals"]);
  assert.equal(eventCount("WeightProposalResolved", id), 2);
  await doWork("submit");
  await waitFor(() => task(id).done, "final confirmation");
  assert.equal(eventCount("OrderUnfulfilled", id), 1);
  if (pilot) {
    await waitFor(
      () =>
        db(
          "framework",
          `select count(*) from workflow_resumes r join workflow_runs w on r.run_id=w.id where w.input::jsonb->>'order'='${id}' and w.input::jsonb->>'version'='2'`,
        ) !== "0" || observed(id) === "pending",
      "late signal received before restart",
    );
    const fault = spawnSync("infra/run", ["queue:work", "--sleep=1"], {
      env: { ...process.env, STOP_AFTER_WORKFLOW_EFFECT: id },
      timeout: 25000,
    });
    assert.equal(
      fault.status,
      77,
      "Workflow did not reach its recorded effect",
    );
    assert.notEqual(observed(id), "completed");
    db(
      "framework",
      `update workflow_runs set leased_until=clock_timestamp()-interval '1 second' where input::jsonb->>'order'='${id}' and input::jsonb->>'version'='2'`,
    );
    execFileSync("infra/run", ["workflow:recover"]);
  }
  control("up");
  if (pilot)
    await waitFor(() => observed(id) === "completed", "restart after signal");
  if (pilot) {
    for (const kind of ["WeightProposalOpened", "WeightProposalResolved"]) {
      const event = db(
        "sales",
        `insert into failures(consumer,event_id,envelope) select 'observe',event_id,envelope from outbox where envelope->'event'->>'order'='${id}' and envelope->'event'->>'version'='2' and envelope->'event'->>'kind'='${kind}' returning event_id`,
      );
      execFileSync("infra/run", ["delivery:retry", "observe", event]);
    }
    assert.equal(eventCount("WeightProposalResolved", id), 2);
    assert.equal(
      db(
        "framework",
        `select count(*) from workflow_runs where input::jsonb->>'order'='${id}' and status='completed'`,
      ),
      "2",
    );
    console.log(
      "Workflow restart after an effect, late signal and duplicate inputs passed",
    );
  }
  console.log(
    "Withdrawal, replacement, clock precedence and empty receipt passed",
  );
  // A different order receives no customer request at all. Only the scheduled scan can close it.
  await act(customer, {
    action: "set",
    product: "grapes",
    quantity: 750,
    version: version + 2,
  });
  control("stop-one", "replica");
  control("stop-one", "worker");
  const silent = (
    await act(customer, { action: "place", version: version + 3 })
  ).id;
  assert.match(silent, /^[a-f0-9-]{36}$/);
  // Replay an undecodable-at-the-time event after deploying its decoder, before normal delivery.
  assert.equal(task(silent), null);
  const parked = JSON.parse(
    db(
      "sales",
      `select envelope from outbox where envelope->'event'->>'order'='${silent}' and envelope->'event'->>'kind'='OrderPlaced'`,
    ),
  );
  const seq = 1000000000 + Number(parked.revision);
  const encoded = Buffer.from(JSON.stringify(parked)).toString("hex");
  db(
    "fulfillment",
    `insert into rejected_deliveries(consumer,sequence,subject,payload) values ('fulfillment',${seq},'shop.sales',decode('${encoded}','hex'))`,
  );
  execFileSync("infra/run", [
    "delivery:retry",
    "fulfillment",
    "sequence-" + seq,
  ]);
  assert.ok(task(silent));
  assert.equal(
    db(
      "fulfillment",
      `select count(*) from retries where event_id='${parked.id}'`,
    ),
    "1",
  );
  control("up");
  control("replica");
  await waitFor(() => Boolean(task(silent)), "second preparation");
  await act(p, { action: "claim", order: silent, version: 0 });
  await act(p, { action: "measure", order: silent, version: 1, ...pack });
  await waitFor(
    () => eventCount("WeightProposalOpened", silent) === 1,
    "silent proposal",
  );
  if (pilot)
    await waitFor(() => observed(silent) === "waiting", "recorded wait");
  control("stop-one", "scheduler");
  const start = Date.now();
  db(
    "sales",
    `update proposals set deadline=1 where order_id='${silent}' and product='grapes' and version=1`,
  );
  assert.match(inspect(), /^oldest_overdue_ms=[1-9]/m);
  const recoveryStart = Date.now();
  // Two concurrent schedule launches compete over the same overdue row.
  const run = promisify(execFile);
  const runners = [
    run("infra/run", ["schedule:run"], { timeout: 75000 }),
    run("infra/run", ["schedule:run"], { timeout: 75000 }),
  ];
  const launched = Promise.allSettled(runners);
  await waitFor(
    () => task(silent).reason === "Expired",
    "unattended scheduled expiry",
  );
  metrics.scheduledMs = Date.now() - start;
  metrics.recoveryMs = Date.now() - recoveryStart;
  assert.match(inspect(), /^oldest_overdue_ms=0/m);
  await Promise.all([
    run("infra/run", ["sales:expire-proposals"]),
    run("infra/run", ["sales:expire-proposals"]),
  ]);
  control("up");
  assert.equal(eventCount("WeightProposalResolved", silent), 1);
  await act(p, {
    action: "submit",
    order: silent,
    version: task(silent).version,
  });
  await waitFor(() => task(silent).done, "silent confirmation");
  if (pilot)
    await waitFor(() => observed(silent) === "completed", "observed expiry");
  console.log(
    "Unattended scheduled expiry passed in",
    metrics.scheduledMs,
    "ms",
  );
  await shortage();
  const valid = new Ajv({ strict: false }).compile(
    JSON.parse(fs.readFileSync("contracts/events.schema.json")),
  );
  for (const name of ["sales", "fulfillment"]) {
    const rows = db(
      name,
      "select envelope from outbox order by sequence",
    ).split("\n");
    for (const row of rows)
      assert.ok(valid(JSON.parse(row)), JSON.stringify(valid.errors));
    metrics[name + "Events"] = rows.length;
  }
  assert.equal(
    db(
      "fulfillment",
      "select has_schema_privilege(current_user,'sales','usage')",
    ),
    "f",
  );
  assert.equal(
    db(
      "sales",
      "select has_schema_privilege(current_user,'fulfillment','usage')",
    ),
    "f",
  );
  assert.deepEqual(
    (await launched).map((r) => r.status),
    ["fulfilled", "fulfilled"],
  );
  assert.equal(eventCount("WeightProposalResolved", silent), 1);
  assert.equal(
    db(
      "fulfillment",
      `select count(*) from outbox where envelope->>'cause'='${parked.id}' and envelope->'event'->>'kind'='AssignmentChanged'`,
    ),
    "1",
  );
  console.log(
    "Overlapping scheduler and manual recovery, event contracts and database grants passed",
  );
};
try {
  await asserts();
  fs.mkdirSync("target/evidence", { recursive: true });
  fs.writeFileSync(
    "target/evidence/recovery-" + (pilot ? "pilot" : "baseline") + ".json",
    JSON.stringify(metrics),
  );
} finally {
  await b.close();
  control("stop-one", "replica");
  control("up");
}
