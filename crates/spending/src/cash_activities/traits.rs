use anyhow::Result;
use async_trait::async_trait;

use super::model::{
    CashActivity, CashActivityFilter, CashActivitySearchRequest, CashActivitySearchResponse,
};
use super::service::CashActivityService;

/// Read-only surface of `CashActivityService` consumed by agent tools.
/// Mirrors the inherent method signatures exactly; extend (don't change)
/// when write tools need more of the service.
#[async_trait]
pub trait CashActivityServiceTrait: Send + Sync {
    async fn list(&self, filter: CashActivityFilter) -> Result<Vec<CashActivity>> {
        Ok(self
            .search(CashActivitySearchRequest {
                account_ids: filter.account_ids,
                start_date: filter.start_date,
                end_date: filter.end_date,
                activity_types: filter.activity_types,
                limit: 1_000,
                ..Default::default()
            })
            .await?
            .items)
    }
    async fn search(&self, req: CashActivitySearchRequest) -> Result<CashActivitySearchResponse>;
    async fn get_by_activity_ids(&self, activity_ids: &[String]) -> Result<Vec<CashActivity>>;
}

#[async_trait]
impl CashActivityServiceTrait for CashActivityService {
    async fn list(&self, filter: CashActivityFilter) -> Result<Vec<CashActivity>> {
        CashActivityService::list(self, filter).await
    }
    async fn search(&self, req: CashActivitySearchRequest) -> Result<CashActivitySearchResponse> {
        CashActivityService::search(self, req).await
    }

    async fn get_by_activity_ids(&self, activity_ids: &[String]) -> Result<Vec<CashActivity>> {
        CashActivityService::get_by_activity_ids(self, activity_ids).await
    }
}
