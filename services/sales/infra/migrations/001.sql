CREATE TABLE IF NOT EXISTS offers (
    product text PRIMARY KEY,
    name text NOT NULL CHECK (octet_length(name) BETWEEN 1 AND 80),
    unit text NOT NULL CHECK (unit IN ('kg','each')),
    price numeric NOT NULL CHECK (price > 0 AND price <= 1000000 AND price = round(price,2)),
    previous_price numeric CHECK (previous_price > 0 AND previous_price <= 1000000 AND previous_price = round(previous_price,2)),
    published boolean NOT NULL,
    version bigint NOT NULL CHECK (version > 0),
    image text NOT NULL
);

CREATE TABLE IF NOT EXISTS baskets (
    customer text PRIMARY KEY,
    version bigint NOT NULL CHECK (version >= 0)
);
CREATE TABLE IF NOT EXISTS basket_lines (
    customer text NOT NULL REFERENCES baskets(customer),
    product text NOT NULL REFERENCES offers(product),
    name text NOT NULL,
    unit text NOT NULL CHECK (unit IN ('kg','each')),
    price numeric NOT NULL CHECK (price > 0 AND price <= 1000000 AND price = round(price,2)),
    requested numeric NOT NULL CHECK (requested BETWEEN 1 AND 1000000 AND requested = trunc(requested)),
    PRIMARY KEY (customer, product)
);
CREATE TABLE IF NOT EXISTS orders (
    order_id text PRIMARY KEY,
    customer text NOT NULL,
    placed_at bigint NOT NULL,
    stage text NOT NULL CHECK (stage IN ('preparing','checking','ready','unfulfilled')),
    revision bigint NOT NULL CHECK (revision >= 0),
    total numeric CHECK (total >= 0 AND total < 'Infinity'::numeric AND total = round(total,2)),
    CHECK ((stage = 'preparing') = (revision = 0)),
    CHECK ((stage IN ('ready','unfulfilled')) = (total IS NOT NULL)),
    CHECK (stage <> 'unfulfilled' OR total = 0)
);
CREATE INDEX IF NOT EXISTS customer_orders ON orders(customer, placed_at DESC, order_id);
CREATE TABLE IF NOT EXISTS order_lines (
    order_id text NOT NULL REFERENCES orders(order_id),
    product text NOT NULL REFERENCES offers(product),
    name text NOT NULL,
    unit text NOT NULL CHECK (unit IN ('kg','each')),
    price numeric NOT NULL CHECK (price > 0 AND price <= 1000000 AND price = round(price,2)),
    requested numeric NOT NULL CHECK (requested BETWEEN 1 AND 1000000 AND requested = trunc(requested)),
    advance boolean NOT NULL CHECK (NOT advance OR unit = 'kg'),
    PRIMARY KEY (order_id, product)
);
CREATE TABLE IF NOT EXISTS reported_packs (
    order_id text NOT NULL,
    product text NOT NULL,
    version bigint NOT NULL CHECK (version > 0),
    quantity numeric NOT NULL CHECK (quantity BETWEEN 0 AND 1000000 AND quantity = trunc(quantity)),
    reason text,
    PRIMARY KEY (order_id, product),
    FOREIGN KEY (order_id, product) REFERENCES order_lines(order_id, product),
    CHECK ((quantity = 0) = (reason IS NOT NULL)),
    CHECK (reason IS NULL OR octet_length(reason) BETWEEN 1 AND 128)
);
CREATE TABLE IF NOT EXISTS proposals (
    order_id text NOT NULL,
    product text NOT NULL,
    version bigint NOT NULL CHECK (version > 0),
    grams numeric CHECK (grams BETWEEN 1 AND 1000000 AND grams = trunc(grams)),
    deadline bigint,
    outcome text CHECK (outcome IN ('Approved','Declined','Expired','Withdrawn')),
    PRIMARY KEY (order_id, product, version),
    FOREIGN KEY (order_id, product) REFERENCES order_lines(order_id, product),
    -- A withdrawal can precede the measurement. No fictitious weight or deadline.
    CHECK ((grams IS NULL) = (deadline IS NULL)),
    CHECK (grams IS NOT NULL OR outcome IS NOT DISTINCT FROM 'Withdrawn')
);
CREATE INDEX IF NOT EXISTS pending_by_deadline ON proposals(deadline, order_id, product, version) WHERE outcome IS NULL;

INSERT INTO offers(product,name,unit,price,published,version,image) VALUES
    ('grapes','Black grapes','kg',4.50,true,1,'grapes'),
    ('avocado','Hass avocado','each',2.00,true,1,'avocado'),
    ('strawberries','Strawberries','kg',8.90,true,1,'strawberries'),
    ('oranges','Valencia oranges','kg',3.50,true,1,'oranges'),
    ('pears','Williams pears','kg',3.80,true,1,'pears'),
    ('tomatoes','Vine tomatoes','kg',5.20,true,1,'tomatoes'),
    ('kiwi','Green kiwi','each',0.95,true,1,'kiwi'),
    ('apples','Gala apples','kg',3.25,true,1,'apples')
ON CONFLICT DO NOTHING;
