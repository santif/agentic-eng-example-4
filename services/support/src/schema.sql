CREATE TABLE IF NOT EXISTS state (
    id boolean PRIMARY KEY CHECK (id), revision bigint NOT NULL, document jsonb NOT NULL
);
CREATE TABLE IF NOT EXISTS commands (
    actor text NOT NULL, command_key text NOT NULL, input jsonb NOT NULL, result jsonb NOT NULL,
    operation text NOT NULL, PRIMARY KEY(actor,operation,command_key)
);
-- Upgrade existing local data without losing original command receipts.
DO $migration$
BEGIN
    IF NOT EXISTS (SELECT FROM information_schema.columns WHERE table_schema=current_schema()
                   AND table_name='commands' AND column_name='operation') THEN
        ALTER TABLE commands ADD COLUMN operation text;
        UPDATE commands SET operation=input->>'action';
        ALTER TABLE commands ALTER COLUMN operation SET NOT NULL;
        ALTER TABLE commands DROP CONSTRAINT commands_pkey,
            ADD PRIMARY KEY(actor,operation,command_key);
    END IF;
END
$migration$;
CREATE TABLE IF NOT EXISTS inbox (
    consumer text NOT NULL, event_id uuid NOT NULL, applied_at timestamptz DEFAULT clock_timestamp(),
    PRIMARY KEY(consumer,event_id)
);
CREATE TABLE IF NOT EXISTS outbox (
    sequence bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    event_id uuid UNIQUE NOT NULL, envelope jsonb NOT NULL, lease uuid, until_at timestamptz,
    created_at timestamptz DEFAULT clock_timestamp(), published_at timestamptz
);
CREATE INDEX IF NOT EXISTS unpublished ON outbox(sequence) WHERE published_at IS NULL;
CREATE TABLE IF NOT EXISTS failures (
    consumer text NOT NULL, event_id uuid NOT NULL, envelope jsonb NOT NULL,
    failed_at timestamptz DEFAULT clock_timestamp(), attempts integer NOT NULL DEFAULT 1,
    PRIMARY KEY(consumer,event_id)
);
CREATE TABLE IF NOT EXISTS retries (
    consumer text NOT NULL,event_id uuid NOT NULL,actor text NOT NULL,requested_at timestamptz DEFAULT clock_timestamp()
);
CREATE TABLE IF NOT EXISTS rejected_deliveries (
    consumer text NOT NULL, sequence bigint NOT NULL, subject text NOT NULL, payload bytea NOT NULL,
    failed_at timestamptz NOT NULL DEFAULT clock_timestamp(), PRIMARY KEY(consumer,sequence)
);
