CREATE TABLE IF NOT EXISTS measurements (
    order_id text NOT NULL, product text NOT NULL, version bigint NOT NULL,
    grams numeric NOT NULL CHECK (grams>0), PRIMARY KEY(order_id,product,version)
);
