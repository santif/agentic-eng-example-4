CREATE TABLE IF NOT EXISTS preparations (
    order_id text PRIMARY KEY,
    created_at bigint NOT NULL,
    picker text,
    version bigint NOT NULL CHECK (version >= 0),
    touched_at bigint NOT NULL,
    paused_at bigint,
    revision bigint NOT NULL CHECK (revision >= 0),
    phase text NOT NULL CHECK (phase IN ('open','correction','submitted','done')),
    correction_product text,
    CHECK ((phase = 'correction') = (correction_product IS NOT NULL))
);
CREATE INDEX IF NOT EXISTS active_preparations ON preparations(created_at, order_id) WHERE phase <> 'done';
CREATE TABLE IF NOT EXISTS preparation_lines (
    order_id text NOT NULL REFERENCES preparations(order_id),
    product text NOT NULL,
    name text NOT NULL,
    unit text NOT NULL CHECK (unit IN ('kg','each')),
    price numeric NOT NULL CHECK (price > 0 AND price <= 1000000 AND price = round(price,2)),
    requested numeric NOT NULL CHECK (requested BETWEEN 1 AND 1000000 AND requested = trunc(requested)),
    advance boolean NOT NULL CHECK (NOT advance OR unit = 'kg'),
    version bigint NOT NULL CHECK (version >= 0),
    pack_state text NOT NULL CHECK (pack_state IN ('available','waiting','withdrawing','approved','settled')),
    quantity numeric CHECK (quantity BETWEEN 0 AND 1000000 AND quantity = trunc(quantity)),
    reason text,
    PRIMARY KEY (order_id, product),
    CHECK ((pack_state = 'available') = (quantity IS NULL)),
    CHECK (pack_state = 'available' OR version > 0),
    CHECK (pack_state IN ('available','settled') OR (unit = 'kg' AND quantity > 0)),
    CHECK ((quantity IS NOT DISTINCT FROM 0) = (reason IS NOT NULL)),
    CHECK (reason IS NULL OR octet_length(reason) BETWEEN 1 AND 128)
);
CREATE TABLE IF NOT EXISTS replaced_packs (
    order_id text NOT NULL,
    product text NOT NULL,
    version bigint NOT NULL CHECK (version > 0),
    quantity numeric NOT NULL CHECK (quantity BETWEEN 0 AND 1000000 AND quantity = trunc(quantity)),
    reason text,
    PRIMARY KEY (order_id, product, version),
    FOREIGN KEY (order_id, product) REFERENCES preparation_lines(order_id, product),
    CHECK ((quantity = 0) = (reason IS NOT NULL)),
    CHECK (reason IS NULL OR octet_length(reason) BETWEEN 1 AND 128)
);
CREATE TABLE IF NOT EXISTS measurements (
    order_id text NOT NULL,
    product text NOT NULL,
    version bigint NOT NULL CHECK (version > 0),
    grams numeric NOT NULL CHECK (grams BETWEEN 1 AND 1000000 AND grams = trunc(grams)),
    PRIMARY KEY (order_id, product, version),
    FOREIGN KEY (order_id, product) REFERENCES preparation_lines(order_id, product)
);
