CREATE TABLE IF NOT EXISTS pending (
    order_id text NOT NULL, product text NOT NULL, version bigint NOT NULL,
    deadline bigint NOT NULL, PRIMARY KEY(order_id,product,version)
);
CREATE INDEX IF NOT EXISTS pending_by_deadline ON pending(deadline,order_id);
CREATE TABLE IF NOT EXISTS prices (product text PRIMARY KEY, amount numeric NOT NULL CHECK (amount>0));
CREATE TABLE IF NOT EXISTS receipts (order_id text PRIMARY KEY, amount numeric NOT NULL CHECK (amount>=0));
