CREATE TABLE spending_merchants (
    id TEXT NOT NULL PRIMARY KEY,
    canonical_name TEXT NOT NULL,
    default_category_id TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK (TRIM(canonical_name) <> '')
);

CREATE INDEX idx_spending_merchants_name
    ON spending_merchants(canonical_name COLLATE NOCASE);

ALTER TABLE spending_records ADD COLUMN merchant_id TEXT
    REFERENCES spending_merchants(id) ON DELETE SET NULL;

CREATE TABLE spending_merchant_aliases (
    id TEXT NOT NULL PRIMARY KEY,
    normalized_alias TEXT NOT NULL,
    source TEXT NOT NULL,
    merchant_id TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (normalized_alias, source),
    FOREIGN KEY (merchant_id) REFERENCES spending_merchants(id) ON DELETE CASCADE,
    CHECK (TRIM(normalized_alias) <> ''),
    CHECK (source IN ('manual', 'import', 'rule', 'ai'))
);

CREATE INDEX idx_spending_merchant_aliases_merchant
    ON spending_merchant_aliases(merchant_id);

CREATE TABLE spending_record_links (
    id TEXT NOT NULL PRIMARY KEY,
    from_record_id TEXT NOT NULL,
    to_record_id TEXT NOT NULL,
    relationship_type TEXT NOT NULL,
    source TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE (from_record_id, to_record_id, relationship_type),
    FOREIGN KEY (from_record_id) REFERENCES spending_records(id) ON DELETE CASCADE,
    FOREIGN KEY (to_record_id) REFERENCES spending_records(id) ON DELETE CASCADE,
    CHECK (from_record_id <> to_record_id),
    CHECK (relationship_type IN (
        'refund_of', 'reimbursement_of', 'repayment_of', 'adjustment_of'
    )),
    CHECK (source IN ('manual', 'import', 'rule', 'ai'))
);

CREATE INDEX idx_spending_record_links_target
    ON spending_record_links(to_record_id, relationship_type);
