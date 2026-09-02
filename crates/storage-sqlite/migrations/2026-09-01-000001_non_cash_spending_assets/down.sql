UPDATE accounts
SET meta = json_remove(meta, '$.spending.balanceKind'),
    updated_at = CURRENT_TIMESTAMP
WHERE account_type = 'CASH'
  AND "group" IN ('Points', 'Life / Giftcard')
  AND json_extract(meta, '$.migration.sourceSystem') = 'CSV:MOZE_REALM'
  AND json_extract(meta, '$.spending.balanceKind') IN ('reward', 'stored_value');
