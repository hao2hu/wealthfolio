DROP INDEX IF EXISTS idx_spending_record_links_target;
DROP TABLE IF EXISTS spending_record_links;
DROP INDEX IF EXISTS idx_spending_merchant_aliases_merchant;
DROP TABLE IF EXISTS spending_merchant_aliases;
ALTER TABLE spending_records DROP COLUMN merchant_id;
DROP INDEX IF EXISTS idx_spending_merchants_name;
DROP TABLE IF EXISTS spending_merchants;
