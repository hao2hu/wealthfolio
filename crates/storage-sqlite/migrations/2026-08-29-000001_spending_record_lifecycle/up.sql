-- Keep canonical spending-record membership aligned with every Activity write
-- path, including imports, provider sync, desktop, web, and future tools.
-- SQLite triggers make this atomic without coupling wealthfolio-core to the
-- spending crate.

CREATE TRIGGER spending_record_after_activity_insert
AFTER INSERT ON activities
WHEN UPPER(COALESCE(NEW.activity_type_override, NEW.activity_type)) IN (
        'DEPOSIT', 'WITHDRAWAL', 'TRANSFER_IN', 'TRANSFER_OUT',
        'FEE', 'TAX', 'INTEREST', 'CREDIT'
    )
    AND EXISTS (
        SELECT 1 FROM accounts
        WHERE id = NEW.account_id
          AND UPPER(account_type) IN ('CASH', 'CREDIT_CARD')
    )
BEGIN
    INSERT OR IGNORE INTO spending_records (
        id, title, original_description, memo, occurred_at, source_system,
        source_scope, source_record_id, import_run_id, review_state,
        created_at, updated_at
    ) VALUES (
        'spending-record:' || NEW.id, NULL, NEW.notes, NULL, NEW.activity_date,
        NEW.source_system, NEW.account_id, NEW.source_record_id, NEW.import_run_id,
        CASE WHEN NEW.needs_review = 1 THEN 'needs_review' ELSE 'confirmed' END,
        NEW.created_at, NEW.updated_at
    );

    INSERT OR IGNORE INTO spending_record_activities (
        activity_id, record_id, role, sort_order, created_at, updated_at
    ) VALUES (
        NEW.id,
        'spending-record:' || NEW.id,
        CASE UPPER(COALESCE(NEW.activity_type_override, NEW.activity_type))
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
        NEW.created_at,
        NEW.updated_at
    );
END;

CREATE TRIGGER spending_record_after_activity_update
AFTER UPDATE OF account_id, activity_type, activity_type_override, activity_date,
    notes, source_system, source_record_id, import_run_id, needs_review, updated_at
ON activities
BEGIN
    -- Remove membership when an Activity moves out of spending scope. The
    -- existing cleanup trigger removes its parent only when it becomes empty.
    DELETE FROM spending_record_activities
    WHERE activity_id = NEW.id
      AND (
          UPPER(COALESCE(NEW.activity_type_override, NEW.activity_type)) NOT IN (
              'DEPOSIT', 'WITHDRAWAL', 'TRANSFER_IN', 'TRANSFER_OUT',
              'FEE', 'TAX', 'INTEREST', 'CREDIT'
          )
          OR NOT EXISTS (
              SELECT 1 FROM accounts
              WHERE id = NEW.account_id
                AND UPPER(account_type) IN ('CASH', 'CREDIT_CARD')
          )
      );

    -- Repair a missing parent and membership when an Activity enters scope.
    INSERT OR IGNORE INTO spending_records (
        id, title, original_description, memo, occurred_at, source_system,
        source_scope, source_record_id, import_run_id, review_state,
        created_at, updated_at
    )
    SELECT
        'spending-record:' || NEW.id, NULL, NEW.notes, NULL, NEW.activity_date,
        NEW.source_system, NEW.account_id, NEW.source_record_id, NEW.import_run_id,
        CASE WHEN NEW.needs_review = 1 THEN 'needs_review' ELSE 'confirmed' END,
        NEW.created_at, NEW.updated_at
    WHERE UPPER(COALESCE(NEW.activity_type_override, NEW.activity_type)) IN (
            'DEPOSIT', 'WITHDRAWAL', 'TRANSFER_IN', 'TRANSFER_OUT',
            'FEE', 'TAX', 'INTEREST', 'CREDIT'
        )
      AND EXISTS (
          SELECT 1 FROM accounts
          WHERE id = NEW.account_id
            AND UPPER(account_type) IN ('CASH', 'CREDIT_CARD')
      );

    INSERT OR IGNORE INTO spending_record_activities (
        activity_id, record_id, role, sort_order, created_at, updated_at
    )
    SELECT
        NEW.id,
        'spending-record:' || NEW.id,
        CASE UPPER(COALESCE(NEW.activity_type_override, NEW.activity_type))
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
        NEW.created_at,
        NEW.updated_at
    WHERE UPPER(COALESCE(NEW.activity_type_override, NEW.activity_type)) IN (
            'DEPOSIT', 'WITHDRAWAL', 'TRANSFER_IN', 'TRANSFER_OUT',
            'FEE', 'TAX', 'INTEREST', 'CREDIT'
        )
      AND EXISTS (
          SELECT 1 FROM accounts
          WHERE id = NEW.account_id
            AND UPPER(account_type) IN ('CASH', 'CREDIT_CARD')
      );

    -- Roles describe the current child fact even for a composite record.
    UPDATE spending_record_activities
    SET role = CASE UPPER(COALESCE(NEW.activity_type_override, NEW.activity_type))
            WHEN 'DEPOSIT' THEN 'receipt'
            WHEN 'INTEREST' THEN 'receipt'
            WHEN 'CREDIT' THEN 'receipt'
            WHEN 'TRANSFER_IN' THEN 'transfer_in'
            WHEN 'TRANSFER_OUT' THEN 'transfer_out'
            WHEN 'FEE' THEN 'fee'
            WHEN 'TAX' THEN 'tax'
            ELSE 'payment'
        END,
        updated_at = NEW.updated_at
    WHERE activity_id = NEW.id;

    -- Only generated one-to-one parents mirror Activity-owned context.
    -- User/importer-authored composite context is never overwritten here.
    UPDATE spending_records
    SET original_description = NEW.notes,
        occurred_at = NEW.activity_date,
        source_system = NEW.source_system,
        source_scope = NEW.account_id,
        source_record_id = NEW.source_record_id,
        import_run_id = NEW.import_run_id,
        review_state = CASE
            WHEN NEW.needs_review = 1 THEN 'needs_review' ELSE 'confirmed'
        END,
        updated_at = NEW.updated_at
    WHERE id = 'spending-record:' || NEW.id;
END;

-- Incremental sync upserts membership by activity_id. When that changes its
-- parent, remove the old parent if it became empty.
CREATE TRIGGER cleanup_reparented_spending_record
AFTER UPDATE OF record_id ON spending_record_activities
WHEN OLD.record_id <> NEW.record_id
  AND NOT EXISTS (
      SELECT 1 FROM spending_record_activities
      WHERE record_id = OLD.record_id
  )
BEGIN
    DELETE FROM spending_records WHERE id = OLD.record_id;
END;
