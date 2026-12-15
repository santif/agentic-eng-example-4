-- Allocate a commit-ordered position only after all aggregate writes are complete.
CREATE TABLE IF NOT EXISTS publication_clock (
    singleton boolean PRIMARY KEY CHECK (singleton),
    revision bigint NOT NULL CHECK (revision >= 0)
);
INSERT INTO publication_clock VALUES (true, 0) ON CONFLICT DO NOTHING;

CREATE TABLE IF NOT EXISTS commands (
    actor text NOT NULL,
    operation text NOT NULL,
    command_key text NOT NULL CHECK (octet_length(command_key) BETWEEN 1 AND 100),
    input_digest bytea NOT NULL CHECK (octet_length(input_digest) = 32),
    receipt_id uuid NOT NULL UNIQUE,
    decided_at bigint NOT NULL,
    outcome text CHECK (outcome IN ('Approved','Declined','Expired')),
    PRIMARY KEY (actor, operation, command_key),
    CHECK ((operation = 'answer') = (outcome IS NOT NULL))
);
CREATE TABLE IF NOT EXISTS inbox (
    consumer text NOT NULL,
    event_id uuid NOT NULL,
    applied_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (consumer, event_id)
);
CREATE TABLE IF NOT EXISTS outbox (
    sequence bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    event_id uuid UNIQUE NOT NULL,
    envelope jsonb NOT NULL CHECK ((envelope->>'id') IS NOT DISTINCT FROM event_id::text),
    lease uuid,
    until_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    published_at timestamptz
);
CREATE INDEX IF NOT EXISTS unpublished ON outbox(sequence) WHERE published_at IS NULL;
CREATE TABLE IF NOT EXISTS failures (
    consumer text NOT NULL,
    event_id uuid NOT NULL,
    envelope jsonb NOT NULL CHECK ((envelope->>'id') IS NOT DISTINCT FROM event_id::text),
    failed_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    attempts integer NOT NULL DEFAULT 1,
    PRIMARY KEY (consumer, event_id)
);
CREATE TABLE IF NOT EXISTS retries (
    retry_id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    consumer text NOT NULL,
    event_id uuid NOT NULL,
    actor text NOT NULL,
    requested_at timestamptz NOT NULL DEFAULT clock_timestamp()
);
CREATE TABLE IF NOT EXISTS rejected_deliveries (
    consumer text NOT NULL,
    sequence bigint NOT NULL,
    subject text NOT NULL,
    payload bytea NOT NULL,
    failed_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (consumer, sequence)
);
