use async_trait::async_trait;

use crate::Result;

use super::{NewUnit, NewUnitValuation, Unit, UnitValuation};

#[async_trait]
pub trait UnitRepositoryTrait: Send + Sync {
    async fn list(&self, include_archived: bool) -> Result<Vec<Unit>>;
    async fn get(&self, code: &str) -> Result<Option<Unit>>;
    async fn create(&self, unit: NewUnit) -> Result<Unit>;
    async fn create_valuation(&self, valuation: NewUnitValuation) -> Result<UnitValuation>;
    async fn list_all_valuations(&self) -> Result<Vec<UnitValuation>>;
    async fn list_valuations(
        &self,
        from_unit_code: &str,
        to_unit_code: &str,
    ) -> Result<Vec<UnitValuation>>;
}
