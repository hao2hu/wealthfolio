-- Moze represents reward programs and gift cards as cash-like transaction
-- accounts. Preserve those transaction semantics while marking their balances
-- as non-cash assets for portfolio and net-worth reporting.
UPDATE accounts
SET meta = json_set(
        CASE
            WHEN json_valid(meta) THEN meta
            ELSE '{}'
        END,
        '$.spending.balanceKind',
        CASE "group"
            WHEN 'Points' THEN 'reward'
            ELSE 'stored_value'
        END
    ),
    updated_at = CURRENT_TIMESTAMP
WHERE account_type = 'CASH'
  AND "group" IN ('Points', 'Life / Giftcard')
  AND json_extract(
        CASE
            WHEN json_valid(meta) THEN meta
            ELSE '{}'
        END,
        '$.migration.sourceSystem'
      ) = 'CSV:MOZE_REALM';
