use std::collections::HashSet;
use std::sync::Arc;

use anyhow::{anyhow, Result};
use chrono::{Duration, NaiveDate};
use rust_decimal::Decimal;
use wealthfolio_core::activities::{ActivityServiceTrait, ActivityStatus, NewActivity};

use super::calculator::{local_noon_utc, next_after, occurrences_between};
use super::{
    NewSpendingSchedule, ScheduleOccurrenceStatus, SpendingSchedule, SpendingScheduleOccurrence,
    SpendingScheduleRepositoryTrait, SpendingScheduleStatus,
};
use crate::activity_assignments::{
    ActivityTaxonomyAssignmentService, NewActivityTaxonomyAssignment,
};
use crate::labels::{
    SpendingLabelAssignmentSource, SpendingLabelRepositoryTrait, SpendingLabelReviewState,
};
use crate::records::{
    NewSpendingRecord, NewSpendingRecordActivity, SpendingRecordRepositoryTrait,
    SpendingRecordReviewState,
};

pub struct SpendingScheduleService {
    repository: Arc<dyn SpendingScheduleRepositoryTrait>,
    activity_service: Arc<dyn ActivityServiceTrait>,
    record_repository: Arc<dyn SpendingRecordRepositoryTrait>,
    label_repository: Arc<dyn SpendingLabelRepositoryTrait>,
    assignment_service: Arc<ActivityTaxonomyAssignmentService>,
}

impl SpendingScheduleService {
    pub fn new(
        repository: Arc<dyn SpendingScheduleRepositoryTrait>,
        activity_service: Arc<dyn ActivityServiceTrait>,
        record_repository: Arc<dyn SpendingRecordRepositoryTrait>,
        label_repository: Arc<dyn SpendingLabelRepositoryTrait>,
        assignment_service: Arc<ActivityTaxonomyAssignmentService>,
    ) -> Self {
        Self {
            repository,
            activity_service,
            record_repository,
            label_repository,
            assignment_service,
        }
    }

    pub async fn list(&self) -> Result<Vec<SpendingSchedule>> {
        self.repository.list().await
    }

    pub async fn create(&self, mut schedule: NewSpendingSchedule) -> Result<SpendingSchedule> {
        schedule.name = schedule.name.trim().to_string();
        schedule.timezone = schedule.timezone.trim().to_string();
        validate_schedule(&schedule)?;
        self.validate_labels(&schedule.template.label_ids).await?;
        self.repository.create(schedule).await
    }

    pub async fn list_occurrences(
        &self,
        schedule_id: Option<&str>,
        through: Option<NaiveDate>,
    ) -> Result<Vec<SpendingScheduleOccurrence>> {
        self.repository.list_occurrences(schedule_id, through).await
    }

    pub async fn materialize_until(
        &self,
        through: NaiveDate,
    ) -> Result<Vec<SpendingScheduleOccurrence>> {
        let mut materialized = Vec::new();
        for schedule in self
            .repository
            .list()
            .await?
            .into_iter()
            .filter(|item| item.status == SpendingScheduleStatus::Active)
        {
            let dates = occurrences_between(
                schedule.start_date,
                schedule.frequency,
                schedule.interval,
                schedule.next_occurrence,
                through,
                schedule.end_date,
            );
            if dates.is_empty() {
                continue;
            }
            let occurrences = dates
                .iter()
                .map(|date| SpendingScheduleOccurrence {
                    id: format!("schedule-occurrence:{}:{date}", schedule.id),
                    schedule_id: schedule.id.clone(),
                    scheduled_for: *date,
                    spending_record_id: None,
                    status: ScheduleOccurrenceStatus::Upcoming,
                    template_version: schedule.template_version,
                    created_at: chrono::Utc::now(),
                    updated_at: chrono::Utc::now(),
                })
                .collect();
            materialized.extend(self.repository.insert_occurrences(occurrences).await?);
            let last = *dates.last().expect("non-empty dates");
            if let Some(next) = next_after(
                schedule.start_date,
                schedule.frequency,
                schedule.interval,
                last,
            ) {
                self.repository
                    .set_next_occurrence(&schedule.id, next)
                    .await?;
            }
        }
        Ok(materialized)
    }

    pub async fn generate_occurrence(
        &self,
        occurrence_id: &str,
    ) -> Result<SpendingScheduleOccurrence> {
        let occurrence = self
            .repository
            .get_occurrence(occurrence_id)
            .await?
            .ok_or_else(|| anyhow!("schedule occurrence not found"))?;
        if occurrence.status != ScheduleOccurrenceStatus::Upcoming {
            return Ok(occurrence);
        }
        let schedule = self
            .repository
            .get(&occurrence.schedule_id)
            .await?
            .ok_or_else(|| anyhow!("schedule not found"))?;
        let record_id = format!("spending-record:schedule:{}", occurrence.id);
        if self.record_repository.get(&record_id).await?.is_some() {
            return self
                .repository
                .set_occurrence_status(
                    &occurrence.id,
                    ScheduleOccurrenceStatus::Generated,
                    Some(&record_id),
                )
                .await;
        }

        let occurred_at = local_noon_utc(occurrence.scheduled_for, &schedule.timezone)?;
        let mut created_activities = Vec::with_capacity(schedule.template.activities.len());
        for (index, template) in schedule.template.activities.iter().enumerate() {
            let source_id = format!("{}:{index}", occurrence.id);
            let activity = self
                .activity_service
                .create_activity(NewActivity {
                    id: None,
                    account_id: template.account_id.clone(),
                    asset: None,
                    activity_type: template.activity_type.clone(),
                    subtype: template.subtype.clone(),
                    activity_date: occurred_at.to_rfc3339(),
                    quantity: None,
                    unit_price: None,
                    currency: template.currency.clone(),
                    fee: None,
                    tax: None,
                    amount: Some(template.amount),
                    status: Some(ActivityStatus::Pending),
                    notes: template.notes.clone(),
                    fx_rate: None,
                    metadata: Some(
                        serde_json::json!({
                            "scheduleId": schedule.id,
                            "occurrenceId": occurrence.id,
                            "scheduledFor": occurrence.scheduled_for,
                        })
                        .to_string(),
                    ),
                    needs_review: Some(false),
                    source_system: Some("SCHEDULE".to_string()),
                    source_record_id: Some(source_id.clone()),
                    source_group_id: Some(occurrence.id.clone()),
                    idempotency_key: Some(source_id),
                    import_run_id: None,
                })
                .await?;
            created_activities.push((activity, template));
        }

        self.record_repository
            .create(NewSpendingRecord {
                id: Some(record_id.clone()),
                title: schedule
                    .template
                    .title
                    .clone()
                    .or(Some(schedule.name.clone())),
                original_description: None,
                memo: schedule.template.memo.clone(),
                occurred_at,
                source_system: Some("SCHEDULE".to_string()),
                source_scope: Some(schedule.id.clone()),
                source_record_id: Some(occurrence.id.clone()),
                import_run_id: None,
                review_state: SpendingRecordReviewState::Confirmed,
                merchant_id: None,
                activities: created_activities
                    .iter()
                    .enumerate()
                    .map(|(index, (activity, template))| NewSpendingRecordActivity {
                        activity_id: activity.id.clone(),
                        role: template.role,
                        sort_order: Some(index as i32),
                    })
                    .collect(),
            })
            .await?;

        for (activity, template) in &created_activities {
            for assignment in &template.category_assignments {
                self.assignment_service
                    .upsert(NewActivityTaxonomyAssignment {
                        id: None,
                        activity_id: activity.id.clone(),
                        taxonomy_id: assignment.taxonomy_id.clone(),
                        category_id: assignment.category_id.clone(),
                        weight: 10_000,
                        source: "rule".to_string(),
                    })
                    .await?;
            }
            for label_id in &schedule.template.label_ids {
                self.label_repository
                    .assign(
                        activity.id.clone(),
                        label_id.clone(),
                        SpendingLabelAssignmentSource::Rule,
                        None,
                        SpendingLabelReviewState::Confirmed,
                    )
                    .await?;
            }
        }

        self.repository
            .set_occurrence_status(
                &occurrence.id,
                ScheduleOccurrenceStatus::Generated,
                Some(&record_id),
            )
            .await
    }

    pub async fn skip_occurrence(&self, id: &str) -> Result<SpendingScheduleOccurrence> {
        let occurrence = self
            .repository
            .get_occurrence(id)
            .await?
            .ok_or_else(|| anyhow!("schedule occurrence not found"))?;
        if occurrence.status != ScheduleOccurrenceStatus::Upcoming {
            return Err(anyhow!("only upcoming occurrences can be skipped"));
        }
        self.repository
            .set_occurrence_status(id, ScheduleOccurrenceStatus::Skipped, None)
            .await
    }

    pub async fn link_existing_record(
        &self,
        occurrence_id: &str,
        record_id: &str,
        overridden: bool,
    ) -> Result<SpendingScheduleOccurrence> {
        if self.record_repository.get(record_id).await?.is_none() {
            return Err(anyhow!("spending record not found"));
        }
        let occurrence = self
            .repository
            .get_occurrence(occurrence_id)
            .await?
            .ok_or_else(|| anyhow!("schedule occurrence not found"))?;
        if occurrence.status == ScheduleOccurrenceStatus::Skipped {
            return Err(anyhow!("a skipped occurrence cannot be linked"));
        }
        self.repository
            .set_occurrence_status(
                occurrence_id,
                if overridden {
                    ScheduleOccurrenceStatus::Overridden
                } else {
                    ScheduleOccurrenceStatus::Generated
                },
                Some(record_id),
            )
            .await
    }

    pub async fn set_status(
        &self,
        id: &str,
        status: SpendingScheduleStatus,
    ) -> Result<SpendingSchedule> {
        let schedule = self
            .repository
            .get(id)
            .await?
            .ok_or_else(|| anyhow!("schedule not found"))?;
        let end_date = (status == SpendingScheduleStatus::Ended)
            .then(|| schedule.next_occurrence - Duration::days(1))
            .or(schedule.end_date);
        self.repository.set_status(id, status, end_date).await
    }

    pub async fn replace_from(
        &self,
        id: &str,
        effective_date: NaiveDate,
        mut successor: NewSpendingSchedule,
    ) -> Result<SpendingSchedule> {
        let existing = self
            .repository
            .get(id)
            .await?
            .ok_or_else(|| anyhow!("schedule not found"))?;
        if effective_date <= existing.start_date {
            return Err(anyhow!("successor must start after the existing schedule"));
        }
        self.repository
            .set_status(
                id,
                SpendingScheduleStatus::Ended,
                Some(effective_date - Duration::days(1)),
            )
            .await?;
        successor.predecessor_id = Some(id.to_string());
        successor.start_date = effective_date;
        self.create(successor).await
    }

    async fn validate_labels(&self, label_ids: &[String]) -> Result<()> {
        if label_ids.is_empty() {
            return Ok(());
        }
        let existing = self
            .label_repository
            .list(false)
            .await?
            .into_iter()
            .map(|label| label.id)
            .collect::<HashSet<_>>();
        if let Some(unknown) = label_ids.iter().find(|id| !existing.contains(*id)) {
            return Err(anyhow!("schedule references unknown label {unknown}"));
        }
        Ok(())
    }
}

fn validate_schedule(schedule: &NewSpendingSchedule) -> Result<()> {
    if schedule.name.is_empty() {
        return Err(anyhow!("schedule name cannot be blank"));
    }
    schedule
        .timezone
        .parse::<chrono_tz::Tz>()
        .map_err(|_| anyhow!("invalid IANA timezone"))?;
    if schedule.interval == 0 {
        return Err(anyhow!("schedule interval must be positive"));
    }
    if schedule
        .end_date
        .is_some_and(|end| end < schedule.start_date)
    {
        return Err(anyhow!("schedule end date cannot precede its start date"));
    }
    if schedule.needs_review && schedule.review_reason.as_deref().is_none_or(str::is_empty) {
        return Err(anyhow!("review-required schedules need a reason"));
    }
    if schedule.template.activities.is_empty() {
        return Err(anyhow!(
            "schedule template must contain at least one activity"
        ));
    }
    let mut taxonomies = HashSet::new();
    for activity in &schedule.template.activities {
        if activity.account_id.trim().is_empty() || activity.activity_type.trim().is_empty() {
            return Err(anyhow!("schedule activities require an account and type"));
        }
        if activity.amount <= Decimal::ZERO {
            return Err(anyhow!("schedule activity amounts must be positive"));
        }
        if !wealthfolio_core::units::is_valid_unit_code(&activity.currency) {
            return Err(anyhow!("schedule activity has an invalid unit code"));
        }
        taxonomies.clear();
        if activity
            .category_assignments
            .iter()
            .any(|assignment| !taxonomies.insert(assignment.taxonomy_id.as_str()))
        {
            return Err(anyhow!(
                "schedule activity cannot assign two categories in one taxonomy"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::SpendingRecordActivityRole;
    use crate::schedules::{ScheduleActivityTemplate, ScheduleFrequency, SpendingScheduleTemplate};

    fn schedule() -> NewSpendingSchedule {
        NewSpendingSchedule {
            id: None,
            name: "Rent".to_string(),
            timezone: "America/Vancouver".to_string(),
            frequency: ScheduleFrequency::Monthly,
            interval: 1,
            start_date: NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
            end_date: None,
            template: SpendingScheduleTemplate {
                title: None,
                memo: None,
                activities: vec![ScheduleActivityTemplate {
                    account_id: "cash".to_string(),
                    activity_type: "WITHDRAWAL".to_string(),
                    subtype: None,
                    amount: Decimal::from(1000),
                    currency: "CAD".to_string(),
                    notes: None,
                    role: SpendingRecordActivityRole::Payment,
                    category_assignments: Vec::new(),
                }],
                label_ids: Vec::new(),
            },
            predecessor_id: None,
            source_system: None,
            source_record_id: None,
            needs_review: false,
            review_reason: None,
        }
    }

    #[test]
    fn validates_representative_schedule() {
        validate_schedule(&schedule()).unwrap();
    }

    #[test]
    fn review_required_import_needs_a_reason() {
        let mut value = schedule();
        value.needs_review = true;
        assert!(validate_schedule(&value).is_err());
    }
}
