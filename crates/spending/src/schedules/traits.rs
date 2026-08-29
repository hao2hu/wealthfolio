use anyhow::Result;
use async_trait::async_trait;
use chrono::NaiveDate;

use super::SpendingScheduleService;
use super::{
    NewSpendingSchedule, ScheduleOccurrenceStatus, SpendingSchedule, SpendingScheduleOccurrence,
    SpendingScheduleStatus,
};

#[async_trait]
pub trait SpendingScheduleRepositoryTrait: Send + Sync {
    async fn list(&self) -> Result<Vec<SpendingSchedule>>;
    async fn get(&self, id: &str) -> Result<Option<SpendingSchedule>>;
    async fn create(&self, schedule: NewSpendingSchedule) -> Result<SpendingSchedule>;
    async fn set_status(
        &self,
        id: &str,
        status: SpendingScheduleStatus,
        end_date: Option<NaiveDate>,
    ) -> Result<SpendingSchedule>;
    async fn set_next_occurrence(&self, id: &str, date: NaiveDate) -> Result<()>;
    async fn list_occurrences(
        &self,
        schedule_id: Option<&str>,
        through: Option<NaiveDate>,
    ) -> Result<Vec<SpendingScheduleOccurrence>>;
    async fn get_occurrence(&self, id: &str) -> Result<Option<SpendingScheduleOccurrence>>;
    async fn insert_occurrences(
        &self,
        occurrences: Vec<SpendingScheduleOccurrence>,
    ) -> Result<Vec<SpendingScheduleOccurrence>>;
    async fn set_occurrence_status(
        &self,
        id: &str,
        status: ScheduleOccurrenceStatus,
        spending_record_id: Option<&str>,
    ) -> Result<SpendingScheduleOccurrence>;
}

#[async_trait]
pub trait SpendingScheduleServiceTrait: Send + Sync {
    async fn list(&self) -> Result<Vec<SpendingSchedule>>;
    async fn list_occurrences(
        &self,
        schedule_id: Option<&str>,
        through: Option<NaiveDate>,
    ) -> Result<Vec<SpendingScheduleOccurrence>>;
}

#[async_trait]
impl SpendingScheduleServiceTrait for SpendingScheduleService {
    async fn list(&self) -> Result<Vec<SpendingSchedule>> {
        SpendingScheduleService::list(self).await
    }

    async fn list_occurrences(
        &self,
        schedule_id: Option<&str>,
        through: Option<NaiveDate>,
    ) -> Result<Vec<SpendingScheduleOccurrence>> {
        SpendingScheduleService::list_occurrences(self, schedule_id, through).await
    }
}
