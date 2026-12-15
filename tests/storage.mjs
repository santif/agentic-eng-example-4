// Check the installed database as each context's own role.
import { env } from "./harness.mjs";
import { execFileSync } from "node:child_process";
import assert from "node:assert/strict";
import fs from "node:fs";
const spec = JSON.parse(fs.readFileSync("contracts/storage.json"));
function query(role, sql) {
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
      "shop",
      "-c",
      sql,
    ],
    {
      encoding: "utf8",
      env: { ...process.env, PGPASSWORD: env[role.toUpperCase() + "_SECRET"] },
    },
  ).trim();
}
for (const role of ["sales", "fulfillment"]) {
  const schema = JSON.parse(
    query(
      role,
      `
    SELECT json_object_agg(t.relname, json_build_object(
      'columns', (SELECT json_object_agg(a.attname, format_type(a.atttypid, a.atttypmod))
                  FROM pg_attribute a WHERE a.attrelid=t.oid AND a.attnum>0 AND NOT a.attisdropped),
      'nullable', COALESCE((SELECT json_agg(a.attname ORDER BY a.attnum)
          FROM pg_attribute a WHERE a.attrelid=t.oid AND a.attnum>0 AND NOT a.attisdropped AND NOT a.attnotnull),'[]'::json),
      'key', (SELECT json_agg(a.attname ORDER BY k.ordinality) FROM pg_index i
              CROSS JOIN LATERAL unnest(i.indkey) WITH ORDINALITY k(attnum, ordinality)
              JOIN pg_attribute a ON a.attrelid=t.oid AND a.attnum=k.attnum
              WHERE i.indrelid=t.oid AND i.indisprimary)))
    FROM pg_class t WHERE t.relnamespace=current_schema()::regnamespace AND t.relkind='r'`,
    ),
  );
  assert.deepEqual(
    schema,
    { ...spec.shared, ...spec[role] },
    role + " installed schema",
  );
  for (const [name, table] of Object.entries(schema)) {
    for (const [column, type] of Object.entries(table.columns)) {
      if (type === "json" || type === "jsonb")
        assert.ok(
          ["outbox", "failures"].includes(name) && column === "envelope",
        );
    }
  }
  assert.equal(
    query(
      role,
      "SELECT count(*) FROM pg_constraint WHERE connamespace=current_schema()::regnamespace AND NOT convalidated",
    ),
    "0",
  );
  assert.equal(
    query(
      role,
      "SELECT count(*) FROM outbox WHERE event_id::text IS DISTINCT FROM envelope->>'id' OR envelope->>'source' IS DISTINCT FROM current_schema()::text",
    ),
    "0",
  );
}
assert.equal(
  query(
    "sales",
    "SELECT count(*) FROM pg_indexes WHERE schemaname=current_schema() AND indexname='pending_by_deadline' AND indexdef LIKE '%WHERE (outcome IS NULL)%'",
  ),
  "1",
);
assert.equal(
  query(
    "sales",
    "SELECT count(*) FROM proposals WHERE grams IS NULL AND (deadline IS NOT NULL OR outcome IS DISTINCT FROM 'Withdrawn')",
  ),
  "0",
);
assert.equal(
  query(
    "fulfillment",
    "SELECT count(*) FROM measurements WHERE grams <= 0 OR trunc(grams) <> grams",
  ),
  "0",
);
console.log(
  "Installed relations, primary keys, nullability, envelope identity and deadline index passed",
);
