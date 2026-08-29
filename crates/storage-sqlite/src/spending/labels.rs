use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::db::{get_connection, DbPool, WriteHandle};
use crate::errors::StorageError;
use crate::schema::{spending_activity_labels, spending_labels};
use wealthfolio_spending::labels::{
    NewSpendingLabel, SpendingActivityLabel, SpendingLabel, SpendingLabelAssignmentSource,
    SpendingLabelRepositoryTrait, SpendingLabelReviewState,
};

#[derive(Queryable, Selectable, Insertable, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = spending_labels)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
struct SpendingLabelDb {
    id: String,
    name: String,
    description: Option<String>,
    color: Option<String>,
    starts_on: Option<String>,
    ends_on: Option<String>,
    archived_at: Option<String>,
    source_system: Option<String>,
    source_record_id: Option<String>,
    created_at: String,
    updated_at: String,
}

impl crate::sync::SyncOutboxModel for SpendingLabelDb {
    const ENTITY: wealthfolio_core::sync::SyncEntity =
        wealthfolio_core::sync::SyncEntity::SpendingLabel;
    fn sync_entity_id(&self) -> &str {
        &self.id
    }
}

#[derive(Queryable, Selectable, Insertable, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = spending_activity_labels)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
struct SpendingActivityLabelDb {
    id: String,
    activity_id: String,
    label_id: String,
    source: String,
    confidence: Option<f64>,
    review_state: String,
    created_at: String,
    updated_at: String,
}

impl crate::sync::SyncOutboxModel for SpendingActivityLabelDb {
    const ENTITY: wealthfolio_core::sync::SyncEntity =
        wealthfolio_core::sync::SyncEntity::SpendingActivityLabel;
    fn sync_entity_id(&self) -> &str {
        &self.id
    }
}

pub struct SpendingLabelRepository {
    pool: Arc<DbPool>,
    writer: WriteHandle,
}

impl SpendingLabelRepository {
    pub fn new(pool: Arc<DbPool>, writer: WriteHandle) -> Self {
        Self { pool, writer }
    }
}

#[async_trait]
impl SpendingLabelRepositoryTrait for SpendingLabelRepository {
    async fn list(&self, include_archived: bool) -> Result<Vec<SpendingLabel>> {
        let mut conn = get_connection(&self.pool).map_err(anyhow::Error::from)?;
        let mut query = spending_labels::table.into_boxed();
        if !include_archived {
            query = query.filter(spending_labels::archived_at.is_null());
        }
        let rows = query
            .order((spending_labels::name.asc(), spending_labels::id.asc()))
            .select(SpendingLabelDb::as_select())
            .load(&mut conn)
            .map_err(StorageError::from)?;
        rows.into_iter().map(label_from_db).collect()
    }

    async fn create(&self, label: NewSpendingLabel) -> Result<SpendingLabel> {
        let id = label.id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let now = chrono::Utc::now().to_rfc3339();
        let row = SpendingLabelDb {
            id,
            name: label.name,
            description: label.description,
            color: label.color,
            starts_on: label.starts_on,
            ends_on: label.ends_on,
            archived_at: None,
            source_system: label.source_system,
            source_record_id: label.source_record_id,
            created_at: now.clone(),
            updated_at: now,
        };
        let stored = self
            .writer
            .exec_tx(move |tx| {
                diesel::insert_into(spending_labels::table)
                    .values(&row)
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                tx.insert(&row)?;
                Ok(row)
            })
            .await?;
        label_from_db(stored)
    }

    async fn list_for_activities(
        &self,
        activity_ids: &[String],
    ) -> Result<HashMap<String, Vec<SpendingLabel>>> {
        if activity_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let mut conn = get_connection(&self.pool).map_err(anyhow::Error::from)?;
        let rows: Vec<(String, SpendingLabelDb)> = spending_activity_labels::table
            .inner_join(spending_labels::table)
            .filter(spending_activity_labels::activity_id.eq_any(activity_ids))
            .filter(spending_activity_labels::review_state.eq("confirmed"))
            .select((
                spending_activity_labels::activity_id,
                SpendingLabelDb::as_select(),
            ))
            .order((spending_labels::name.asc(), spending_labels::id.asc()))
            .load(&mut conn)
            .map_err(StorageError::from)?;
        let mut result = HashMap::new();
        for (activity_id, row) in rows {
            result
                .entry(activity_id)
                .or_insert_with(Vec::new)
                .push(label_from_db(row)?);
        }
        Ok(result)
    }

    async fn assign(
        &self,
        activity_id: String,
        label_id: String,
        source: SpendingLabelAssignmentSource,
        confidence: Option<f64>,
        review_state: SpendingLabelReviewState,
    ) -> Result<SpendingActivityLabel> {
        let stored = self
            .writer
            .exec_tx(move |tx| {
                let existing = spending_activity_labels::table
                    .filter(spending_activity_labels::activity_id.eq(&activity_id))
                    .filter(spending_activity_labels::label_id.eq(&label_id))
                    .select(SpendingActivityLabelDb::as_select())
                    .first::<SpendingActivityLabelDb>(tx.conn())
                    .optional()
                    .map_err(StorageError::from)?;

                // Explicit confirmed user data wins over rule/AI proposals.
                if let Some(existing) = existing.as_ref() {
                    if existing.source == "manual"
                        && existing.review_state == "confirmed"
                        && source != SpendingLabelAssignmentSource::Manual
                    {
                        return Ok(existing.clone());
                    }
                }

                let now = chrono::Utc::now().to_rfc3339();
                let row = SpendingActivityLabelDb {
                    id: existing
                        .map(|item| item.id)
                        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
                    activity_id,
                    label_id,
                    source: source.as_str().to_string(),
                    confidence,
                    review_state: review_state.as_str().to_string(),
                    created_at: now.clone(),
                    updated_at: now,
                };
                diesel::insert_into(spending_activity_labels::table)
                    .values(&row)
                    .on_conflict((
                        spending_activity_labels::activity_id,
                        spending_activity_labels::label_id,
                    ))
                    .do_update()
                    .set((
                        spending_activity_labels::source.eq(&row.source),
                        spending_activity_labels::confidence.eq(row.confidence),
                        spending_activity_labels::review_state.eq(&row.review_state),
                        spending_activity_labels::updated_at.eq(&row.updated_at),
                    ))
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                tx.update(&row)?;
                Ok(row)
            })
            .await
            .map_err(anyhow::Error::from)?;
        assignment_from_db(stored)
    }

    async fn unassign(&self, activity_id: &str, label_id: &str) -> Result<()> {
        let activity_id = activity_id.to_string();
        let label_id = label_id.to_string();
        self.writer
            .exec_tx(move |tx| {
                let existing_id = spending_activity_labels::table
                    .filter(spending_activity_labels::activity_id.eq(&activity_id))
                    .filter(spending_activity_labels::label_id.eq(&label_id))
                    .select(spending_activity_labels::id)
                    .first::<String>(tx.conn())
                    .optional()
                    .map_err(StorageError::from)?;
                diesel::delete(
                    spending_activity_labels::table
                        .filter(spending_activity_labels::activity_id.eq(activity_id))
                        .filter(spending_activity_labels::label_id.eq(label_id)),
                )
                .execute(tx.conn())
                .map_err(StorageError::from)?;
                if let Some(id) = existing_id {
                    tx.delete::<SpendingActivityLabelDb>(id);
                }
                Ok(())
            })
            .await
            .map_err(Into::into)
    }
}

fn parse_dt(value: &str) -> Result<chrono::NaiveDateTime> {
    Ok(chrono::DateTime::parse_from_rfc3339(value)?.naive_utc())
}

fn label_from_db(row: SpendingLabelDb) -> Result<SpendingLabel> {
    Ok(SpendingLabel {
        id: row.id,
        name: row.name,
        description: row.description,
        color: row.color,
        starts_on: row.starts_on,
        ends_on: row.ends_on,
        archived_at: row.archived_at,
        source_system: row.source_system,
        source_record_id: row.source_record_id,
        created_at: parse_dt(&row.created_at)?,
        updated_at: parse_dt(&row.updated_at)?,
    })
}

fn assignment_from_db(row: SpendingActivityLabelDb) -> Result<SpendingActivityLabel> {
    let source = match row.source.as_str() {
        "manual" => SpendingLabelAssignmentSource::Manual,
        "import" => SpendingLabelAssignmentSource::Import,
        "rule" => SpendingLabelAssignmentSource::Rule,
        "ai" => SpendingLabelAssignmentSource::Ai,
        value => anyhow::bail!("invalid spending label assignment source: {value}"),
    };
    let review_state = match row.review_state.as_str() {
        "proposed" => SpendingLabelReviewState::Proposed,
        "confirmed" => SpendingLabelReviewState::Confirmed,
        "rejected" => SpendingLabelReviewState::Rejected,
        value => anyhow::bail!("invalid spending label review state: {value}"),
    };
    Ok(SpendingActivityLabel {
        id: row.id,
        activity_id: row.activity_id,
        label_id: row.label_id,
        source,
        confidence: row.confidence,
        review_state,
        created_at: parse_dt(&row.created_at)?,
        updated_at: parse_dt(&row.updated_at)?,
    })
}

#[cfg(test)]
mod tests {
    use super::{spending_activity_labels, spending_labels};
    use diesel::connection::SimpleConnection;
    use diesel::prelude::*;
    use diesel::sqlite::SqliteConnection;
    use diesel::Connection;

    #[test]
    fn migration_backfills_events_and_keeps_legacy_writes_compatible() {
        let mut conn = SqliteConnection::establish(":memory:").unwrap();
        conn.batch_execute(
            r#"
            PRAGMA foreign_keys = ON;
            CREATE TABLE activities (id TEXT PRIMARY KEY);
            CREATE TABLE spending_event_types (
                id TEXT PRIMARY KEY, key TEXT, name TEXT NOT NULL, color TEXT,
                created_at TEXT NOT NULL, updated_at TEXT NOT NULL
            );
            CREATE TABLE spending_events (
                id TEXT PRIMARY KEY, name TEXT NOT NULL, description TEXT,
                event_type_id TEXT NOT NULL REFERENCES spending_event_types(id),
                start_date TEXT NOT NULL, end_date TEXT NOT NULL,
                created_at TEXT NOT NULL, updated_at TEXT NOT NULL
            );
            CREATE TABLE spending_activity_events (
                activity_id TEXT PRIMARY KEY REFERENCES activities(id) ON DELETE CASCADE,
                event_id TEXT NOT NULL REFERENCES spending_events(id) ON DELETE CASCADE,
                created_at TEXT NOT NULL, updated_at TEXT NOT NULL
            );
            INSERT INTO activities VALUES ('activity-1');
            INSERT INTO spending_event_types VALUES (
                'travel', 'travel', 'Travel', '#336699',
                '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'
            );
            INSERT INTO spending_events VALUES (
                'trip', 'Representative Trip', 'Test trip', 'travel',
                '2026-08-01', '2026-08-05',
                '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'
            );
            INSERT INTO spending_activity_events VALUES (
                'activity-1', 'trip',
                '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'
            );
            "#,
        )
        .unwrap();
        conn.batch_execute(include_str!(
            "../../migrations/2026-08-29-000004_unified_spending_labels/up.sql"
        ))
        .unwrap();

        let label_count: i64 = spending_labels::table
            .count()
            .get_result(&mut conn)
            .unwrap();
        let assignment_count: i64 = spending_activity_labels::table
            .count()
            .get_result(&mut conn)
            .unwrap();
        assert_eq!(label_count, 1);
        assert_eq!(assignment_count, 1);

        conn.batch_execute(
            "UPDATE spending_events SET name = 'Renamed Trip', updated_at = '2026-02-01T00:00:00Z' WHERE id = 'trip';",
        )
        .unwrap();
        let name: String = spending_labels::table
            .find("trip")
            .select(spending_labels::name)
            .first(&mut conn)
            .unwrap();
        assert_eq!(name, "Renamed Trip");

        conn.batch_execute(
            r#"
            INSERT INTO activities VALUES ('activity-2');
            INSERT INTO spending_labels (
                id, name, starts_on, ends_on, source_system, source_record_id
            ) VALUES (
                'trip-2', 'Restored Label', '2026-09-01', '2026-09-02',
                'wealthfolio_event', 'trip-2'
            );
            INSERT INTO spending_activity_labels (
                id, activity_id, label_id, source, review_state
            ) VALUES (
                'restored-assignment', 'activity-2', 'trip-2', 'manual', 'confirmed'
            );
            INSERT INTO spending_events VALUES (
                'trip-2', 'Replayed Event', NULL, 'travel',
                '2026-09-01', '2026-09-02',
                '2026-01-01T00:00:00Z', '2026-03-01T00:00:00Z'
            );
            "#,
        )
        .unwrap();
        let restored_assignment_count: i64 = spending_activity_labels::table
            .filter(spending_activity_labels::id.eq("restored-assignment"))
            .count()
            .get_result(&mut conn)
            .unwrap();
        assert_eq!(restored_assignment_count, 1);
    }
}
