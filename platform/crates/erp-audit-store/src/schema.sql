CREATE TABLE __table__ (
    id uuid NOT NULL DEFAULT uuidv7(),
    occurred_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    actor_user_id bigint,
    actor_type text NOT NULL CHECK(actor_type IN ('user','system','support','anonymous')),
    tenant_id uuid,
    company_id uuid,
    correlation_id uuid NOT NULL,
    ip inet,
    user_agent varchar(256),
    event_type varchar(80) NOT NULL,
    subject_type varchar(48) NOT NULL,
    subject_id varchar(128),
    before_state jsonb,
    after_state jsonb,
    CONSTRAINT pk___table__ PRIMARY KEY(occurred_at,id),
    CHECK (octet_length(before_state::text) <= 4096 AND jsonb_typeof(before_state)='object'),
    CHECK (octet_length(after_state::text) <= 4096 AND jsonb_typeof(after_state)='object')
) PARTITION BY RANGE (occurred_at);
CREATE INDEX ix___table____time ON __table__ USING brin(occurred_at);
CREATE INDEX ix___table____correlation ON __table__(correlation_id);
CREATE INDEX ix___table____company_time ON __table__(company_id, occurred_at);
CREATE FUNCTION __table___immutable() RETURNS trigger LANGUAGE plpgsql AS $fn$
BEGIN
    RAISE EXCEPTION 'audit.append_only' USING ERRCODE='42501';
END
$fn$;
CREATE TRIGGER reject_mutation BEFORE UPDATE OR DELETE ON __table__
    FOR EACH ROW EXECUTE FUNCTION __table___immutable();
CREATE TRIGGER reject_truncate BEFORE TRUNCATE ON __table__
    FOR EACH STATEMENT EXECUTE FUNCTION __table___immutable();
DO $ddl$
DECLARE
    month_start date := date_trunc('month',now() AT TIME ZONE 'UTC')::date;
    child text;
BEGIN
    FOR n IN 0..12 LOOP
        child := '__table___' || to_char(month_start,'YYYYMM');
        EXECUTE format('CREATE TABLE %I PARTITION OF __table__ FOR VALUES FROM (%L) TO (%L)',
            child, month_start::timestamp AT TIME ZONE 'UTC', (month_start + interval '1 month') AT TIME ZONE 'UTC');
        month_start := month_start + interval '1 month';
    END LOOP;
    CREATE TABLE __table___default PARTITION OF __table__ DEFAULT;
    FOR child IN SELECT relname FROM pg_class WHERE oid IN
        (SELECT inhrelid FROM pg_inherits WHERE inhparent='__table__'::regclass)
    LOOP
        EXECUTE format('CREATE TRIGGER reject_truncate BEFORE TRUNCATE ON %I FOR EACH STATEMENT EXECUTE FUNCTION __table___immutable()',child);
        EXECUTE format('REVOKE ALL ON %I FROM PUBLIC',child);
        IF to_regrole('erp_app') IS NOT NULL THEN
            EXECUTE format('REVOKE ALL ON %I FROM erp_app',child);
        END IF;
    END LOOP;
    REVOKE ALL ON __table__ FROM PUBLIC;
    IF to_regrole('erp_app') IS NOT NULL THEN
        REVOKE ALL ON __table__ FROM erp_app;
        GRANT SELECT, INSERT ON __table__ TO erp_app;
    END IF;
END
$ddl$;
