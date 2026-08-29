//! Unified overlapping labels for projects, events, and tags.

pub mod model;
pub mod service;
pub mod traits;

pub use model::{
    NewSpendingLabel, SpendingActivityLabel, SpendingLabel, SpendingLabelAssignmentSource,
    SpendingLabelReviewState,
};
pub use service::SpendingLabelService;
pub use traits::SpendingLabelRepositoryTrait;
