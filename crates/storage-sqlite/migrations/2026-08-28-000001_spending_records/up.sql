-- Canonical spending-record identity. A record is the transaction a person
-- recognizes; activities remain the account-affecting economic facts.
--
-- This first slice deliberately backfills one record per eligible activity.
-- Deterministic transfer grouping is a later domain-service operation because
-- legacy source_group_id values can be incomplete or malformed.

CREATE TABLE spending_records (
    id TEXT NOT NULL PRIMARY KEY,
    title TEXT,
    original_description TEXT,
    memo TEXT,
    occurred_at TEXT NOT NULL,
    source_system TEXT,
    source_scope TEXT,
    source_record_id TEXT,
    import_run_id TEXT,
    review_state TEXT NOT NULL DEFAULT 'confirmed',
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),

    FOREIGN KEY (import_run_id) REFERENCES import_runs(id) ON DELETE SET NULL,
    CHECK (review_state IN ('confirmed', 'needs_review'))
);

CREATE INDEX idx_spending_records_occurred_at
    ON spending_records(occurred_at DESC);
CREATE INDEX idx_spending_records_source_identity
    ON spending_records(source_system, source_scope, source_record_id)
    WHERE source_system IS NOT NULL AND source_record_id IS NOT NULL;

CREATE TABLE spending_record_activities (
    activity_id TEXT NOT NULL PRIMARY KEY,
    record_id TEXT NOT NULL,
    role TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),

    FOREIGN KEY (activity_id) REFERENCES activities(id) ON DELETE CASCADE,
    FOREIGN KEY (record_id) REFERENCES spending_records(id) ON DELETE CASCADE,
    CHECK (role IN (
        'payment', 'receipt', 'fee', 'tax', 'discount', 'reward',
        'receivable', 'payable', 'transfer_out', 'transfer_in'
    ))
);

CREATE INDEX idx_spending_record_activities_record
    ON spending_record_activities(record_id, sort_order, activity_id);

-- The activity ID is already globally stable, so the generated record ID is
-- stable across migration retries and devices that possess the same activity.
INSERT INTO spending_records (
    id,
    title,
    original_description,
    memo,
    occurred_at,
    source_system,
    source_scope,
    source_record_id,
    import_run_id,
    review_state,
    created_at,
    updated_at
)
SELECT
    'spending-record:' || a.id,
    NULL,
    a.notes,
    NULL,
    a.activity_date,
    a.source_system,
    a.account_id,
    a.source_record_id,
    a.import_run_id,
    CASE WHEN a.needs_review = 1 THEN 'needs_review' ELSE 'confirmed' END,
    a.created_at,
    a.updated_at
FROM activities a
JOIN accounts account ON account.id = a.account_id
WHERE UPPER(account.account_type) IN ('CASH', 'CREDIT_CARD')
  AND UPPER(COALESCE(a.activity_type_override, a.activity_type)) IN (
      'DEPOSIT', 'WITHDRAWAL', 'TRANSFER_IN', 'TRANSFER_OUT',
      'FEE', 'TAX', 'INTEREST', 'CREDIT'
  );

INSERT INTO spending_record_activities (
    activity_id,
    record_id,
    role,
    sort_order,
    created_at,
    updated_at
)
SELECT
    a.id,
    'spending-record:' || a.id,
    CASE UPPER(COALESCE(a.activity_type_override, a.activity_type))
        WHEN 'DEPOSIT' THEN 'receipt'
        WHEN 'INTEREST' THEN 'receipt'
        WHEN 'CREDIT' THEN 'receipt'
        WHEN 'TRANSFER_IN' THEN 'transfer_in'
        WHEN 'TRANSFER_OUT' THEN 'transfer_out'
        WHEN 'FEE' THEN 'fee'
        WHEN 'TAX' THEN 'tax'
        ELSE 'payment'
    END,
    0,
    a.created_at,
    a.updated_at
FROM activities a
JOIN spending_records record ON record.id = 'spending-record:' || a.id;

-- Preserve the invariant that persisted records cannot remain empty after an
-- activity or membership is deleted.
CREATE TRIGGER cleanup_empty_spending_record
AFTER DELETE ON spending_record_activities
WHEN NOT EXISTS (
    SELECT 1
    FROM spending_record_activities
    WHERE record_id = OLD.record_id
)
BEGIN
    DELETE FROM spending_records WHERE id = OLD.record_id;
END;
