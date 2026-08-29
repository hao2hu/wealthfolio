CREATE TABLE spending_labels (
    id TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    color TEXT,
    starts_on TEXT,
    ends_on TEXT,
    archived_at TEXT,
    source_system TEXT,
    source_record_id TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    CHECK ((starts_on IS NULL AND ends_on IS NULL) OR
           (starts_on IS NOT NULL AND ends_on IS NOT NULL AND starts_on <= ends_on))
);

CREATE UNIQUE INDEX idx_spending_labels_source
    ON spending_labels(source_system, source_record_id)
    WHERE source_system IS NOT NULL AND source_record_id IS NOT NULL;
CREATE INDEX idx_spending_labels_dates ON spending_labels(starts_on, ends_on);

CREATE TABLE spending_activity_labels (
    id TEXT NOT NULL PRIMARY KEY,
    activity_id TEXT NOT NULL REFERENCES activities(id) ON DELETE CASCADE,
    label_id TEXT NOT NULL REFERENCES spending_labels(id) ON DELETE CASCADE,
    source TEXT NOT NULL DEFAULT 'manual'
        CHECK (source IN ('manual', 'import', 'rule', 'ai')),
    confidence REAL,
    review_state TEXT NOT NULL DEFAULT 'confirmed'
        CHECK (review_state IN ('proposed', 'confirmed', 'rejected')),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    UNIQUE(activity_id, label_id),
    CHECK (confidence IS NULL OR (confidence >= 0.0 AND confidence <= 1.0))
);

CREATE INDEX idx_spending_activity_labels_activity ON spending_activity_labels(activity_id);
CREATE INDEX idx_spending_activity_labels_label ON spending_activity_labels(label_id);

-- Existing Events are dated labels. Their type color is copied as presentation
-- metadata only; event type does not become a second classification concept.
INSERT INTO spending_labels (
    id, name, description, color, starts_on, ends_on,
    source_system, source_record_id, created_at, updated_at
)
SELECT event.id, event.name, event.description, event_type.color,
       event.start_date, event.end_date, 'wealthfolio_event', event.id,
       event.created_at, event.updated_at
FROM spending_events event
JOIN spending_event_types event_type ON event_type.id = event.event_type_id;

INSERT INTO spending_activity_labels (
    id, activity_id, label_id, source, review_state, created_at, updated_at
)
SELECT 'spending-label-assignment:' || activity_id || ':' || event_id,
       activity_id, event_id, 'manual', 'confirmed', created_at, updated_at
FROM spending_activity_events;

-- Compatibility window: legacy Event writes remain authoritative for the
-- corresponding dated label while new labels can coexist independently.
CREATE TRIGGER spending_events_sync_label_insert
AFTER INSERT ON spending_events
BEGIN
    INSERT INTO spending_labels (
        id, name, description, color, starts_on, ends_on,
        source_system, source_record_id, created_at, updated_at
    ) VALUES (
        NEW.id, NEW.name, NEW.description,
        (SELECT color FROM spending_event_types WHERE id = NEW.event_type_id),
        NEW.start_date, NEW.end_date, 'wealthfolio_event', NEW.id,
        NEW.created_at, NEW.updated_at
    )
    ON CONFLICT(id) DO UPDATE SET
        name = excluded.name,
        description = excluded.description,
        color = excluded.color,
        starts_on = excluded.starts_on,
        ends_on = excluded.ends_on,
        source_system = excluded.source_system,
        source_record_id = excluded.source_record_id,
        updated_at = excluded.updated_at;
END;

CREATE TRIGGER spending_events_sync_label_update
AFTER UPDATE ON spending_events
BEGIN
    UPDATE spending_labels SET
        name = NEW.name,
        description = NEW.description,
        color = (SELECT color FROM spending_event_types WHERE id = NEW.event_type_id),
        starts_on = NEW.start_date,
        ends_on = NEW.end_date,
        updated_at = NEW.updated_at
    WHERE id = NEW.id;
END;

CREATE TRIGGER spending_events_sync_label_delete
AFTER DELETE ON spending_events
BEGIN
    DELETE FROM spending_labels WHERE id = OLD.id AND source_system = 'wealthfolio_event';
END;

CREATE TRIGGER spending_activity_events_sync_label_insert
AFTER INSERT ON spending_activity_events
BEGIN
    INSERT OR REPLACE INTO spending_activity_labels (
        id, activity_id, label_id, source, review_state, created_at, updated_at
    ) VALUES (
        'spending-label-assignment:' || NEW.activity_id || ':' || NEW.event_id,
        NEW.activity_id, NEW.event_id, 'manual', 'confirmed', NEW.created_at, NEW.updated_at
    );
END;

CREATE TRIGGER spending_activity_events_sync_label_update
AFTER UPDATE ON spending_activity_events
BEGIN
    DELETE FROM spending_activity_labels
    WHERE activity_id = OLD.activity_id AND label_id = OLD.event_id;
    INSERT OR REPLACE INTO spending_activity_labels (
        id, activity_id, label_id, source, review_state, created_at, updated_at
    ) VALUES (
        'spending-label-assignment:' || NEW.activity_id || ':' || NEW.event_id,
        NEW.activity_id, NEW.event_id, 'manual', 'confirmed', NEW.created_at, NEW.updated_at
    );
END;

CREATE TRIGGER spending_activity_events_sync_label_delete
AFTER DELETE ON spending_activity_events
BEGIN
    DELETE FROM spending_activity_labels
    WHERE activity_id = OLD.activity_id AND label_id = OLD.event_id;
END;
