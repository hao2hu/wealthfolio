-- Collapse only transfer groups that satisfy the existing cash-transfer
-- resolver's deterministic shape and whose two legs are already in spending
-- scope. Economic-field similarity is never used as identity.

CREATE TEMP TABLE valid_spending_transfer_groups AS
SELECT a.source_group_id AS group_id
FROM activities a
JOIN accounts account ON account.id = a.account_id
WHERE a.source_group_id IS NOT NULL
  AND TRIM(a.source_group_id) <> ''
GROUP BY a.source_group_id
HAVING COUNT(*) = 2
   AND SUM(CASE
       WHEN UPPER(COALESCE(a.activity_type_override, a.activity_type)) = 'TRANSFER_IN'
       THEN 1 ELSE 0 END) = 1
   AND SUM(CASE
       WHEN UPPER(COALESCE(a.activity_type_override, a.activity_type)) = 'TRANSFER_OUT'
       THEN 1 ELSE 0 END) = 1
   AND SUM(CASE
       WHEN UPPER(account.account_type) IN ('CASH', 'CREDIT_CARD')
       THEN 1 ELSE 0 END) = 2
   AND (
       COUNT(DISTINCT a.account_id) = 2
       OR (
           COUNT(DISTINCT a.account_id) = 1
           AND COUNT(DISTINCT UPPER(TRIM(a.currency))) = 2
           AND SUM(CASE
               WHEN a.amount IS NULL OR CAST(a.amount AS REAL) = 0
               THEN 1 ELSE 0 END) = 0
       )
   );

INSERT OR IGNORE INTO spending_records (
    id, title, original_description, memo, occurred_at, source_system,
    source_scope, source_record_id, import_run_id, review_state,
    created_at, updated_at
)
SELECT
    'spending-record:transfer:' || groups.group_id,
    NULL,
    COALESCE(
        MAX(CASE
            WHEN UPPER(COALESCE(a.activity_type_override, a.activity_type)) = 'TRANSFER_OUT'
            THEN a.notes END),
        MAX(a.notes)
    ),
    NULL,
    MIN(a.activity_date),
    CASE WHEN COUNT(DISTINCT COALESCE(a.source_system, '')) = 1
        THEN MIN(a.source_system) ELSE NULL END,
    'transfer-group',
    groups.group_id,
    CASE WHEN COUNT(DISTINCT COALESCE(a.import_run_id, '')) = 1
        THEN MIN(a.import_run_id) ELSE NULL END,
    CASE WHEN MAX(a.needs_review) = 1 THEN 'needs_review' ELSE 'confirmed' END,
    MIN(a.created_at),
    MAX(a.updated_at)
FROM valid_spending_transfer_groups groups
JOIN activities a ON a.source_group_id = groups.group_id
GROUP BY groups.group_id;

DELETE FROM spending_record_activities
WHERE activity_id IN (
    SELECT a.id
    FROM activities a
    JOIN valid_spending_transfer_groups groups
      ON groups.group_id = a.source_group_id
);

INSERT INTO spending_record_activities (
    activity_id, record_id, role, sort_order, created_at, updated_at
)
SELECT
    a.id,
    'spending-record:transfer:' || groups.group_id,
    CASE UPPER(COALESCE(a.activity_type_override, a.activity_type))
        WHEN 'TRANSFER_OUT' THEN 'transfer_out'
        ELSE 'transfer_in'
    END,
    CASE UPPER(COALESCE(a.activity_type_override, a.activity_type))
        WHEN 'TRANSFER_OUT' THEN 0
        ELSE 1
    END,
    a.created_at,
    a.updated_at
FROM valid_spending_transfer_groups groups
JOIN activities a ON a.source_group_id = groups.group_id;

DROP TABLE valid_spending_transfer_groups;

