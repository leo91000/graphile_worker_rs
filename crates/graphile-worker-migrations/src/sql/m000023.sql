-- graphile-worker-rs:breaking

-- Adding columns changes the result type of cached RETURNING * plans.
ALTER TABLE :GRAPHILE_WORKER_SCHEMA._private_jobs
    ADD COLUMN claim_generation bigint NOT NULL DEFAULT 0,
    ADD COLUMN last_failure_receipt text;

-- graphile-worker-rs:statement

CREATE FUNCTION :GRAPHILE_WORKER_SCHEMA._private_advance_claim_generation()
RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    NEW.claim_generation := OLD.claim_generation + 1;
    RETURN NEW;
END;
$$;

-- graphile-worker-rs:statement

CREATE TRIGGER _private_advance_claim_generation
BEFORE UPDATE OF locked_at, locked_by ON :GRAPHILE_WORKER_SCHEMA._private_jobs
FOR EACH ROW
WHEN (
    NEW.locked_at IS NOT NULL AND (
        NEW.locked_at IS DISTINCT FROM OLD.locked_at
        OR NEW.locked_by IS DISTINCT FROM OLD.locked_by
    )
)
EXECUTE FUNCTION :GRAPHILE_WORKER_SCHEMA._private_advance_claim_generation();
