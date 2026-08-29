DROP TRIGGER IF EXISTS cleanup_empty_spending_record;
DROP INDEX IF EXISTS idx_spending_record_activities_record;
DROP TABLE IF EXISTS spending_record_activities;
DROP INDEX IF EXISTS idx_spending_records_source_identity;
DROP INDEX IF EXISTS idx_spending_records_occurred_at;
DROP TABLE IF EXISTS spending_records;
