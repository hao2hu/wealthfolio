use std::sync::Arc;

use anyhow::{anyhow, Result};
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::db::{get_connection, DbPool, WriteHandle};
use crate::errors::StorageError;
use crate::schema::{spending_schedule_occurrences, spending_schedules};
use wealthfolio_spending::schedules::{
    NewSpendingSchedule, ScheduleFrequency, ScheduleOccurrenceStatus, SpendingSchedule,
    SpendingScheduleOccurrence, SpendingScheduleRepositoryTrait, SpendingScheduleStatus,
    SpendingScheduleTemplate,
};

#[derive(Queryable, Selectable, Insertable, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = spending_schedules)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
struct SpendingScheduleDb {
    id: String,
    name: String,
    timezone: String,
    frequency: String,
    interval_count: i32,
    start_date: String,
    end_date: Option<String>,
    next_occurrence: String,
    status: String,
    template_version: i32,
    template_payload: String,
    predecessor_id: Option<String>,
    source_system: Option<String>,
    source_record_id: Option<String>,
    needs_review: bool,
    review_reason: Option<String>,
    created_at: String,
    updated_at: String,
}

impl crate::sync::SyncOutboxModel for SpendingScheduleDb {
    const ENTITY: wealthfolio_core::sync::SyncEntity =
        wealthfolio_core::sync::SyncEntity::SpendingSchedule;
    fn sync_entity_id(&self) -> &str {
        &self.id
    }
}

#[derive(Queryable, Selectable, Insertable, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = spending_schedule_occurrences)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
struct SpendingScheduleOccurrenceDb {
    id: String,
    schedule_id: String,
    scheduled_for: String,
    spending_record_id: Option<String>,
    status: String,
    template_version: i32,
    created_at: String,
    updated_at: String,
}

impl crate::sync::SyncOutboxModel for SpendingScheduleOccurrenceDb {
    const ENTITY: wealthfolio_core::sync::SyncEntity =
        wealthfolio_core::sync::SyncEntity::SpendingScheduleOccurrence;
    fn sync_entity_id(&self) -> &str {
        &self.id
    }
}

pub struct SpendingScheduleRepository {
    pool: Arc<DbPool>,
    writer: WriteHandle,
}

impl SpendingScheduleRepository {
    pub fn new(pool: Arc<DbPool>, writer: WriteHandle) -> Self {
        Self { pool, writer }
    }
}

#[async_trait]
impl SpendingScheduleRepositoryTrait for SpendingScheduleRepository {
    async fn list(&self) -> Result<Vec<SpendingSchedule>> {
        let mut conn = get_connection(&self.pool).map_err(anyhow::Error::from)?;
        spending_schedules::table
            .order((
                spending_schedules::status.asc(),
                spending_schedules::next_occurrence.asc(),
            ))
            .select(SpendingScheduleDb::as_select())
            .load(&mut conn)
            .map_err(StorageError::from)?
            .into_iter()
            .map(schedule_from_db)
            .collect()
    }

    async fn get(&self, id: &str) -> Result<Option<SpendingSchedule>> {
        let mut conn = get_connection(&self.pool).map_err(anyhow::Error::from)?;
        spending_schedules::table
            .find(id)
            .select(SpendingScheduleDb::as_select())
            .first(&mut conn)
            .optional()
            .map_err(StorageError::from)?
            .map(schedule_from_db)
            .transpose()
    }

    async fn create(&self, schedule: NewSpendingSchedule) -> Result<SpendingSchedule> {
        let now = Utc::now().to_rfc3339();
        let row = SpendingScheduleDb {
            id: schedule
                .id
                .unwrap_or_else(|| uuid::Uuid::now_v7().to_string()),
            name: schedule.name,
            timezone: schedule.timezone,
            frequency: schedule.frequency.as_str().to_string(),
            interval_count: i32::try_from(schedule.interval)
                .map_err(|_| anyhow!("schedule interval is too large"))?,
            start_date: schedule.start_date.to_string(),
            end_date: schedule.end_date.map(|value| value.to_string()),
            next_occurrence: schedule.start_date.to_string(),
            status: SpendingScheduleStatus::Active.as_str().to_string(),
            template_version: 1,
            template_payload: serde_json::to_string(&schedule.template)?,
            predecessor_id: schedule.predecessor_id,
            source_system: schedule.source_system,
            source_record_id: schedule.source_record_id,
            needs_review: schedule.needs_review,
            review_reason: schedule.review_reason,
            created_at: now.clone(),
            updated_at: now,
        };
        let stored = self
            .writer
            .exec_tx(move |tx| {
                diesel::insert_into(spending_schedules::table)
                    .values(&row)
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                tx.insert(&row)?;
                Ok(row)
            })
            .await?;
        schedule_from_db(stored)
    }

    async fn set_status(
        &self,
        id: &str,
        status: SpendingScheduleStatus,
        end_date: Option<NaiveDate>,
    ) -> Result<SpendingSchedule> {
        let id = id.to_string();
        let status = status.as_str().to_string();
        let end_date = end_date.map(|value| value.to_string());
        let stored = self
            .writer
            .exec_tx(move |tx| {
                diesel::update(spending_schedules::table.find(&id))
                    .set((
                        spending_schedules::status.eq(status),
                        spending_schedules::end_date.eq(end_date),
                        spending_schedules::updated_at.eq(Utc::now().to_rfc3339()),
                    ))
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                let row = spending_schedules::table
                    .find(&id)
                    .select(SpendingScheduleDb::as_select())
                    .first(tx.conn())
                    .map_err(StorageError::from)?;
                tx.update(&row)?;
                Ok(row)
            })
            .await?;
        schedule_from_db(stored)
    }

    async fn set_next_occurrence(&self, id: &str, date: NaiveDate) -> Result<()> {
        let id = id.to_string();
        self.writer
            .exec_tx(move |tx| {
                diesel::update(spending_schedules::table.find(&id))
                    .set((
                        spending_schedules::next_occurrence.eq(date.to_string()),
                        spending_schedules::updated_at.eq(Utc::now().to_rfc3339()),
                    ))
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                let row = spending_schedules::table
                    .find(&id)
                    .select(SpendingScheduleDb::as_select())
                    .first(tx.conn())
                    .map_err(StorageError::from)?;
                tx.update(&row)?;
                Ok(())
            })
            .await
            .map_err(Into::into)
    }

    async fn list_occurrences(
        &self,
        schedule_id: Option<&str>,
        through: Option<NaiveDate>,
    ) -> Result<Vec<SpendingScheduleOccurrence>> {
        let mut conn = get_connection(&self.pool).map_err(anyhow::Error::from)?;
        let mut query = spending_schedule_occurrences::table.into_boxed();
        if let Some(schedule_id) = schedule_id {
            query = query.filter(spending_schedule_occurrences::schedule_id.eq(schedule_id));
        }
        if let Some(through) = through {
            query =
                query.filter(spending_schedule_occurrences::scheduled_for.le(through.to_string()));
        }
        query
            .order((
                spending_schedule_occurrences::scheduled_for.asc(),
                spending_schedule_occurrences::id.asc(),
            ))
            .select(SpendingScheduleOccurrenceDb::as_select())
            .load(&mut conn)
            .map_err(StorageError::from)?
            .into_iter()
            .map(occurrence_from_db)
            .collect()
    }

    async fn get_occurrence(&self, id: &str) -> Result<Option<SpendingScheduleOccurrence>> {
        let mut conn = get_connection(&self.pool).map_err(anyhow::Error::from)?;
        spending_schedule_occurrences::table
            .find(id)
            .select(SpendingScheduleOccurrenceDb::as_select())
            .first(&mut conn)
            .optional()
            .map_err(StorageError::from)?
            .map(occurrence_from_db)
            .transpose()
    }

    async fn insert_occurrences(
        &self,
        occurrences: Vec<SpendingScheduleOccurrence>,
    ) -> Result<Vec<SpendingScheduleOccurrence>> {
        if occurrences.is_empty() {
            return Ok(Vec::new());
        }
        let ids = occurrences
            .iter()
            .map(|occurrence| occurrence.id.clone())
            .collect::<Vec<_>>();
        let rows = occurrences
            .into_iter()
            .map(occurrence_to_db)
            .collect::<Vec<_>>();
        let stored = self
            .writer
            .exec_tx(move |tx| {
                for row in &rows {
                    let inserted =
                        diesel::insert_or_ignore_into(spending_schedule_occurrences::table)
                            .values(row)
                            .execute(tx.conn())
                            .map_err(StorageError::from)?;
                    if inserted > 0 {
                        tx.insert(row)?;
                    }
                }
                Ok(spending_schedule_occurrences::table
                    .filter(spending_schedule_occurrences::id.eq_any(ids))
                    .select(SpendingScheduleOccurrenceDb::as_select())
                    .load(tx.conn())
                    .map_err(StorageError::from)?)
            })
            .await?;
        stored.into_iter().map(occurrence_from_db).collect()
    }

    async fn set_occurrence_status(
        &self,
        id: &str,
        status: ScheduleOccurrenceStatus,
        spending_record_id: Option<&str>,
    ) -> Result<SpendingScheduleOccurrence> {
        let id = id.to_string();
        let status = status.as_str().to_string();
        let spending_record_id = spending_record_id.map(str::to_string);
        let stored = self
            .writer
            .exec_tx(move |tx| {
                diesel::update(spending_schedule_occurrences::table.find(&id))
                    .set((
                        spending_schedule_occurrences::status.eq(status),
                        spending_schedule_occurrences::spending_record_id.eq(spending_record_id),
                        spending_schedule_occurrences::updated_at.eq(Utc::now().to_rfc3339()),
                    ))
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                let row = spending_schedule_occurrences::table
                    .find(&id)
                    .select(SpendingScheduleOccurrenceDb::as_select())
                    .first(tx.conn())
                    .map_err(StorageError::from)?;
                tx.update(&row)?;
                Ok(row)
            })
            .await?;
        occurrence_from_db(stored)
    }
}

fn schedule_from_db(row: SpendingScheduleDb) -> Result<SpendingSchedule> {
    Ok(SpendingSchedule {
        id: row.id,
        name: row.name,
        timezone: row.timezone,
        frequency: ScheduleFrequency::parse(&row.frequency)
            .ok_or_else(|| anyhow!("invalid schedule frequency"))?,
        interval: u32::try_from(row.interval_count)?,
        start_date: parse_date(&row.start_date)?,
        end_date: row.end_date.as_deref().map(parse_date).transpose()?,
        next_occurrence: parse_date(&row.next_occurrence)?,
        status: SpendingScheduleStatus::parse(&row.status)
            .ok_or_else(|| anyhow!("invalid schedule status"))?,
        template_version: u32::try_from(row.template_version)?,
        template: serde_json::from_str::<SpendingScheduleTemplate>(&row.template_payload)?,
        predecessor_id: row.predecessor_id,
        source_system: row.source_system,
        source_record_id: row.source_record_id,
        needs_review: row.needs_review,
        review_reason: row.review_reason,
        created_at: parse_datetime(&row.created_at)?,
        updated_at: parse_datetime(&row.updated_at)?,
    })
}

fn occurrence_to_db(value: SpendingScheduleOccurrence) -> SpendingScheduleOccurrenceDb {
    SpendingScheduleOccurrenceDb {
        id: value.id,
        schedule_id: value.schedule_id,
        scheduled_for: value.scheduled_for.to_string(),
        spending_record_id: value.spending_record_id,
        status: value.status.as_str().to_string(),
        template_version: i32::try_from(value.template_version).unwrap_or(i32::MAX),
        created_at: value.created_at.to_rfc3339(),
        updated_at: value.updated_at.to_rfc3339(),
    }
}

fn occurrence_from_db(row: SpendingScheduleOccurrenceDb) -> Result<SpendingScheduleOccurrence> {
    Ok(SpendingScheduleOccurrence {
        id: row.id,
        schedule_id: row.schedule_id,
        scheduled_for: parse_date(&row.scheduled_for)?,
        spending_record_id: row.spending_record_id,
        status: ScheduleOccurrenceStatus::parse(&row.status)
            .ok_or_else(|| anyhow!("invalid schedule occurrence status"))?,
        template_version: u32::try_from(row.template_version)?,
        created_at: parse_datetime(&row.created_at)?,
        updated_at: parse_datetime(&row.updated_at)?,
    })
}

fn parse_date(value: &str) -> Result<NaiveDate> {
    Ok(NaiveDate::parse_from_str(value, "%Y-%m-%d")?)
}

fn parse_datetime(value: &str) -> Result<DateTime<Utc>> {
    Ok(DateTime::parse_from_rfc3339(value)?.with_timezone(&Utc))
}
