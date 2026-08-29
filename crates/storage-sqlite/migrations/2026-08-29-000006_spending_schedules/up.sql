CREATE TABLE spending_schedules (
    id TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL,
    timezone TEXT NOT NULL,
    frequency TEXT NOT NULL CHECK (frequency IN ('daily', 'weekly', 'monthly', 'yearly')),
    interval_count INTEGER NOT NULL CHECK (interval_count > 0),
    start_date TEXT NOT NULL,
    end_date TEXT,
    next_occurrence TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('active', 'paused', 'ended')),
    template_version INTEGER NOT NULL,
    template_payload TEXT NOT NULL,
    predecessor_id TEXT,
    source_system TEXT,
    source_record_id TEXT,
    needs_review INTEGER NOT NULL DEFAULT 0,
    review_reason TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK (end_date IS NULL OR start_date <= end_date)
);

CREATE UNIQUE INDEX idx_spending_schedules_source
    ON spending_schedules(source_system, source_record_id)
    WHERE source_system IS NOT NULL AND source_record_id IS NOT NULL;
CREATE INDEX idx_spending_schedules_due
    ON spending_schedules(status, next_occurrence);

CREATE TABLE spending_schedule_occurrences (
    id TEXT NOT NULL PRIMARY KEY,
    schedule_id TEXT NOT NULL REFERENCES spending_schedules(id) ON DELETE CASCADE,
    scheduled_for TEXT NOT NULL,
    spending_record_id TEXT REFERENCES spending_records(id) ON DELETE SET NULL,
    status TEXT NOT NULL CHECK (status IN ('upcoming', 'generated', 'skipped', 'overridden')),
    template_version INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE(schedule_id, scheduled_for)
);

CREATE INDEX idx_spending_schedule_occurrences_due
    ON spending_schedule_occurrences(status, scheduled_for);
