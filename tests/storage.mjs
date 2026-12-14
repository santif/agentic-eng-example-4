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
    SELECT jsonb_object_agg(t.relname, jsonb_build_object(
      'columns', (SELECT jsonb_object_agg(a.attname, format_type(a.atttypid, a.atttypmod))
                  FROM pg_attribute a WHERE a.attrelid=t.oid AND a.attnum>0 AND NOT a.attisdropped),
      'key', (SELECT jsonb_agg(a.attname ORDER BY k.ordinality) FROM pg_index i
              CROSS JOIN LATERAL unnest(i.indkey) WITH ORDINALITY k(attnum, ordinality)
              JOIN pg_attribute a ON a.attrelid=t.oid AND a.attnum=k.attnum
              WHERE i.indrelid=t.oid AND i.indisprimary)))
    FROM pg_class t WHERE t.relnamespace=current_schema()::regnamespace AND t.relkind='r'`,
    ),
  );
  for (const [name, table] of Object.entries({
    ...spec.shared,
    ...spec[role],
  })) {
    assert.deepEqual(schema[name]?.key, table.key, role + "." + name);
    for (const [column, type] of Object.entries(table.columns)) {
      assert.equal(
        schema[name].columns[column],
        type,
        role + "." + name + "." + column,
      );
    }
  }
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
    `SELECT count(*) FROM state CROSS JOIN LATERAL jsonb_each(document->'orders') o
  LEFT JOIN receipts r ON r.order_id=o.key WHERE (o.value->>'total')::numeric IS DISTINCT FROM r.amount`,
  ),
  "0",
);
assert.equal(
  query(
    "sales",
    `SELECT count(*) FROM state CROSS JOIN LATERAL jsonb_each(document->'offers') o
  LEFT JOIN prices p ON p.product=o.key WHERE (o.value->>'price')::numeric IS DISTINCT FROM p.amount`,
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
  "Context keys, storage types, envelope identity and decimal projections passed",
);
