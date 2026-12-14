// Verify actual workflow rows against the saved commercial history.
import { env } from "./harness.mjs";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
function read(role, db, sql) {
  return JSON.parse(
    execFileSync(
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
        db,
        "-c",
        sql,
      ],
      {
        env: {
          ...process.env,
          PGPASSWORD: env[role.toUpperCase() + "_SECRET"],
        },
        encoding: "utf8",
      },
    ),
  );
}
const expected = read(
  "sales",
  "shop",
  "select coalesce(jsonb_agg(envelope->'event'),'[]') from outbox where envelope->'event'->>'kind'='WeightProposalOpened'",
);
const resolved = read(
  "sales",
  "shop",
  "select coalesce(jsonb_agg(envelope->'event'),'[]') from outbox where envelope->'event'->>'kind'='WeightProposalResolved'",
);
const recent = read(
  "sales",
  "shop",
  "select coalesce(jsonb_agg(envelope->'event'),'[]') from (select envelope from outbox where envelope->'event'->>'kind'='WeightProposalOpened' order by sequence desc limit 3) as recent",
);
const found = read(
  "web",
  "framework",
  "select coalesce(jsonb_agg(jsonb_build_object('input',input::jsonb,'status',status,'output',output)),'[]') from workflow_runs",
);
assert.ok(expected.length >= 3);
if (process.env.PILOT === "on") {
  for (const e of expected) {
    const matching = found.filter(
      ({ input }) =>
        input.order === e.order &&
        input.line === e.line &&
        input.version === e.version,
    );
    assert.equal(matching.length, 1, "One observer per opening");
    assert.equal(matching[0].status, "completed");
    assert.equal(matching[0].input.deadline, e.deadline);
    const resolutions = resolved.filter(
      (result) =>
        result.order === e.order &&
        result.line === e.line &&
        result.version === e.version,
    );
    assert.equal(resolutions.length, 1, "One Sales resolution per opening");
    assert.equal(
      JSON.parse(matching[0].output),
      "Some(" + resolutions[0].outcome + ")",
      "Observer output must match the Sales decision",
    );
  }
} else
  for (const e of recent)
    assert.ok(
      !found.some(({ input }) => input.order === e.order),
      "Baseline started an observer",
    );
console.log(
  "Verified",
  found.length,
  "workflow runs for",
  expected.length,
  "commercial openings",
);
