import Ajv from "ajv/dist/2020.js";
import { readFileSync, readdirSync } from "node:fs";
import assert from "node:assert/strict";
const ajv = new Ajv({ strict: false });
const read = (p) => readFileSync(p, "utf8");
const data = (p) => JSON.parse(read("contracts/" + p + ".json"));
const events = data("events.schema");
const validateEnvelope = ajv.compile(events);
const model = read("services/messages/src/lib.rs")
  .split("pub enum Event {")[1]
  .split("\n}")[0];
const variants = [...model.matchAll(/^    (\w+) \{/gm)].map((m) => m[1]).sort();
const names = events.properties.event.oneOf
  .map((e) => e.properties.kind.const)
  .sort();
assert.deepEqual(names, variants);
const hint = ajv.compile(data("live.schema"));
assert.ok(hint({ source: "sales", revision: 2 }));
assert.ok(!hint({ source: "sales", revision: 2, customer: "forbidden" }));
const spec = data("openapi");
const valid = ajv.compile(
  spec.paths["/commands"].post.requestBody.content["application/json"].schema,
);
const commands = data("examples");
for (const sample of commands) assert.ok(valid(sample));
for (const [action, fields] of [
  ["set", ["product"]],
  ["answer", ["order", "line"]],
]) {
  const validCommand = commands.find((cmd) => cmd.action === action);
  assert.ok(validCommand);
  for (const field of fields) {
    for (const blank of ["", " "])
      assert.ok(!valid({ ...validCommand, [field]: blank }));
  }
}
for (const p of Object.keys(spec.paths))
  assert.ok(read("app/src/web.rs").includes('"' + p + '"'));
assert.ok(!valid({ action: "measure", version: 1 }));
console.log(
  "Validated wire schemas and",
  names.length,
  "integration event kinds",
);

// Detect drift in fields, subject ownership and the documented event catalogue.
const bodies = new Map(
  [...model.matchAll(/^    (\w+) \{\n([\s\S]*?)^    \},/gm)].map(
    ([, key, fields]) => [
      key,
      [
        "kind",
        ...[...fields.matchAll(/^        (\w+):/gm)].map(([, name]) => name),
      ].sort(),
    ],
  ),
);
const owners = new Map(
  [
    ...read("services/messages/src/lib.rs").matchAll(
      /Self::(\w+) \{ \.\. \} => "(\w+)"/g,
    ),
  ].map(([, kind, owner]) => [kind, owner]),
);
const samples = data("event-examples");
assert.deepEqual(samples.map((event) => event.kind).sort(), names);
for (const event of samples) {
  const envelope = {
    id: "00000000-0000-4000-8000-000000000001",
    correlation: "00000000-0000-4000-8000-000000000002",
    cause: null,
    revision: 1,
    contract: 1,
    occurred_at: 10000,
    source: owners.get(event.kind),
    event,
  };
  assert.ok(
    validateEnvelope(envelope),
    JSON.stringify(validateEnvelope.errors),
  );
}
const knowledge = new Map();
for (const path of readdirSync("kb/integration-events").filter((p) =>
  p.startsWith("ie-"),
)) {
  const text = read("kb/integration-events/" + path);
  const field = (name) =>
    JSON.parse(text.match(new RegExp("^x-spec-" + name + ": (.+)$", "m"))[1]);
  const kind = field("event");
  assert.ok(!knowledge.has(kind));
  assert.equal(field("subject"), "shop." + field("owner").toLowerCase());
  assert.equal(owners.get(kind), field("owner").toLowerCase());
  knowledge.set(kind, text);
}
assert.deepEqual([...knowledge.keys()].sort(), names);
for (const schema of events.properties.event.oneOf) {
  const name = schema.properties.kind.const;
  assert.deepEqual([...schema.required].sort(), bodies.get(name), name);
  assert.deepEqual(
    Object.keys(schema.properties).sort(),
    bodies.get(name),
    name,
  );
  assert.equal(schema.additionalProperties, false);
  for (const f of bodies.get(name).filter((f) => f !== "kind"))
    assert.ok(knowledge.get(name).includes("‘" + f + "’"), name + " " + f);
}
for (const constraint of events.allOf) {
  const owner = constraint.if.properties.source.const;
  assert.deepEqual(
    constraint.then.properties.event.properties.kind.enum.sort(),
    names.filter((n) => owners.get(n) === owner),
  );
}
const refusals = data("refusals");
const command = spec.paths["/commands"].post;
const sources = [
  "app/src/web.rs",
  "services/support/src/lib.rs",
  "services/messages/src/lib.rs",
  "services/kernel/src/lib.rs",
  "services/sales/domain/src/lib.rs",
  "services/fulfillment/domain/src/lib.rs",
]
  .map(read)
  .join("\n");
const codes = new Set(Object.values(refusals).flat());
const internal = [
  "invalid_decimal",
  "missing_order",
  "invalid_measurement",
  "invalid_pack",
  "unexpected_line",
];
const domain = read("services/messages/src/lib.rs")
  .split("impl Refusal {")[1]
  .split("impl std::fmt")[0];
for (const [, code] of domain.matchAll(/Self::\w+ => "(\w+)"/g))
  assert.ok(
    codes.has(code) || internal.includes(code),
    "Unmapped refusal " + code,
  );
for (const [status, list] of Object.entries(refusals)) {
  const schema = command.responses[status].content["application/json"].schema;
  const check = ajv.compile(schema);
  for (const code of list)
    assert.ok(sources.includes(JSON.stringify(code)), code);
  for (const error of schema.properties.error.enum) {
    assert.ok(list.includes(error), error);
    assert.ok(check({ error }));
  }
  assert.ok(!check({ error: "unexpected_refusal" }));
}
for (const sample of data("examples"))
  assert.ok(!valid({ ...sample, unknown: true }));
console.log(
  "Verified event owners, required payloads and HTTP denial contracts",
);
const client = read("app/resources/js/shop.js")
  .split("const messages = {")[1]
  .split("};")[0];
for (const code of Object.values(refusals).flat())
  assert.ok(client.includes(code + ":"), "Missing feedback for " + code);

// Check the declared schema offline. The live test checks PostgreSQL's catalogue.
const storage = data("storage");
for (const [section, tables] of Object.entries(storage)) {
  const migration = read(
    section === "shared"
      ? "services/support/src/schema.sql"
      : "services/" + section + "/infra/migrations/001.sql",
  );
  assert.doesNotMatch(migration, /CREATE TABLE IF NOT EXISTS state\b/);
  const definitions = [
    ...migration.matchAll(
      /CREATE TABLE IF NOT EXISTS (\w+) \(\n([\s\S]*?)\n\);/g,
    ),
  ];
  assert.deepEqual(
    definitions.map((m) => m[1]).sort(),
    Object.keys(tables).sort(),
  );
  for (const [, name, ddl] of definitions) {
    const fields = [...ddl.matchAll(/^    ([a-z_]+) ([a-z0-9]+)\b(.*)$/gm)];
    const key = ddl
      .match(/PRIMARY KEY\s*\(([^)]+)\)/)?.[1]
      .split(",")
      .map((s) => s.trim()) ?? [
      fields.find(([, , , tail]) => tail.includes("PRIMARY KEY"))[1],
    ];
    const columns = Object.fromEntries(
      fields.map(([, field, type]) => [
        field,
        type === "timestamptz" ? "timestamp with time zone" : type,
      ]),
    );
    const nullable = fields
      .filter(
        ([, , , tail]) => !/NOT NULL|PRIMARY KEY/.test(tail.split("CHECK")[0]),
      )
      .map(([, field]) => field);
    assert.deepEqual(
      { key, columns, nullable },
      tables[name],
      section + "." + name,
    );
    for (const [column, type] of Object.entries(columns)) {
      if (type === "jsonb" || type === "json")
        assert.ok(
          section === "shared" &&
            ["outbox", "failures"].includes(name) &&
            column === "envelope",
          name + "." + column,
        );
    }
  }
}
const first = {
  id: "fixture",
  revision: 1,
  occurred_at: 1,
  contract: 1,
  correlation: "command",
  cause: null,
  source: "sales",
  event: {
    kind: "OrderPlaced",
    order: "example",
    customer: "owner",
    lines: {
      fruit: {
        name: "Fruit",
        price: "4.50",
        unit: "kg",
        requested: "750",
        advance: true,
      },
    },
  },
};
assert.ok(validateEnvelope(first), JSON.stringify(validateEnvelope.errors));
assert.ok(!validateEnvelope({ ...first, source: "fulfillment" }));
assert.ok(!validateEnvelope({ ...first, contract: 2 }));
assert.ok(!valid({ action: "place", version: 1, advance: "on" }));
