//! Deterministic recurring spending schedules and generated occurrences.

pub mod calculator;
pub mod model;
pub mod service;
pub mod traits;

pub use model::{
    NewSpendingSchedule, ScheduleActivityTemplate, ScheduleCategoryAssignment, ScheduleFrequency,
    ScheduleOccurrenceStatus, SpendingSchedule, SpendingScheduleOccurrence, SpendingScheduleStatus,
    SpendingScheduleTemplate,
};
pub use service::SpendingScheduleService;
pub use traits::{SpendingScheduleRepositoryTrait, SpendingScheduleServiceTrait};
