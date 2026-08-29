CREATE TABLE units (
    code TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL,
    symbol TEXT,
    kind TEXT NOT NULL CHECK (kind IN ('fiat', 'custom_currency', 'reward')),
    decimal_places INTEGER NOT NULL CHECK (decimal_places BETWEEN 0 AND 12),
    valuation_unit_code TEXT REFERENCES units(code) ON DELETE RESTRICT,
    include_in_net_worth INTEGER NOT NULL DEFAULT 1,
    needs_review INTEGER NOT NULL DEFAULT 0,
    archived_at TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK (code <> valuation_unit_code)
);

CREATE TABLE unit_valuations (
    id TEXT NOT NULL PRIMARY KEY,
    from_unit_code TEXT NOT NULL REFERENCES units(code) ON DELETE RESTRICT,
    to_unit_code TEXT NOT NULL REFERENCES units(code) ON DELETE RESTRICT,
    rate TEXT NOT NULL,
    effective_at TEXT NOT NULL,
    source TEXT NOT NULL CHECK (source IN ('market', 'manual', 'import')),
    source_record_id TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK (from_unit_code <> to_unit_code),
    CHECK (CAST(rate AS REAL) > 0)
);

CREATE INDEX idx_unit_valuations_lookup
    ON unit_valuations(from_unit_code, to_unit_code, effective_at DESC);
CREATE UNIQUE INDEX idx_unit_valuations_source
    ON unit_valuations(source, source_record_id)
    WHERE source_record_id IS NOT NULL;

-- Preserve all historical identifiers. Three-letter alphabetic identifiers
-- remain fiat-compatible; other values become review-required custom units.
INSERT OR IGNORE INTO units (
    code, name, kind, decimal_places, include_in_net_worth, needs_review
)
SELECT code,
       code,
       CASE WHEN length(code) = 3 AND code NOT GLOB '*[^A-Za-z]*'
            THEN 'fiat' ELSE 'custom_currency' END,
       2,
       1,
       CASE WHEN length(code) = 3 AND code NOT GLOB '*[^A-Za-z]*'
            THEN 0 ELSE 1 END
FROM (
    SELECT upper(trim(currency)) AS code FROM accounts
    UNION
    SELECT upper(trim(currency)) AS code FROM activities
)
WHERE code <> '';
