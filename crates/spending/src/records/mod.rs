//! Canonical spending records.
//!
//! A record is the transaction a person recognizes. Its child Activities stay
//! in `wealthfolio-core` and remain the only rows that affect account balances.

pub mod model;
pub mod service;
pub mod traits;

pub use model::{
    NewSpendingRecord, NewSpendingRecordActivity, SpendingMerchant, SpendingMerchantAlias,
    SpendingRecord, SpendingRecordActivity, SpendingRecordActivityRole, SpendingRecordContext,
    SpendingRecordDetail, SpendingRecordLink, SpendingRecordLinkType, SpendingRecordMetadataSource,
    SpendingRecordReviewState, UpdateSpendingRecord,
};
pub use service::SpendingRecordService;
pub use traits::SpendingRecordRepositoryTrait;
