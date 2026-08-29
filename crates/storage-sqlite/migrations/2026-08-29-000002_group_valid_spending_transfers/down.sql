CREATE TEMP TABLE grouped_spending_transfer_activities AS
SELECT membership.activity_id, membership.record_id
FROM spending_record_activities membership
WHERE membership.record_id LIKE 'spending-record:transfer:%';

INSERT OR IGNORE INTO spending_records (
    id, title, original_description, memo, occurred_at, source_system,
    source_scope, source_record_id, import_run_id, review_state,
    created_at, updated_at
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
FROM grouped_spending_transfer_activities grouped
JOIN activities a ON a.id = grouped.activity_id;

DELETE FROM spending_record_activities
WHERE activity_id IN (
    SELECT activity_id FROM grouped_spending_transfer_activities
);

INSERT INTO spending_record_activities (
    activity_id, record_id, role, sort_order, created_at, updated_at
)
SELECT
    a.id,
    'spending-record:' || a.id,
    CASE UPPER(COALESCE(a.activity_type_override, a.activity_type))
        WHEN 'TRANSFER_OUT' THEN 'transfer_out'
        ELSE 'transfer_in'
    END,
    0,
    a.created_at,
    a.updated_at
FROM grouped_spending_transfer_activities grouped
JOIN activities a ON a.id = grouped.activity_id;

DROP TABLE grouped_spending_transfer_activities;
