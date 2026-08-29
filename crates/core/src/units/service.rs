use std::sync::Arc;

use rust_decimal::Decimal;

use crate::errors::{Error, ValidationError};
use crate::fx::{FxServiceTrait, NewExchangeRate};
use crate::Result;

use super::{NewUnit, NewUnitValuation, Unit, UnitKind, UnitRepositoryTrait, UnitValuation};

pub struct UnitService {
    repository: Arc<dyn UnitRepositoryTrait>,
    fx_service: Arc<dyn FxServiceTrait>,
}

impl UnitService {
    pub fn new(
        repository: Arc<dyn UnitRepositoryTrait>,
        fx_service: Arc<dyn FxServiceTrait>,
    ) -> Self {
        Self {
            repository,
            fx_service,
        }
    }

    pub async fn list(&self, include_archived: bool) -> Result<Vec<Unit>> {
        self.repository.list(include_archived).await
    }

    pub async fn get(&self, code: &str) -> Result<Option<Unit>> {
        self.repository.get(&normalize_code(code)).await
    }

    pub async fn list_all_valuations(&self) -> Result<Vec<UnitValuation>> {
        self.repository.list_all_valuations().await
    }

    pub async fn create(&self, mut unit: NewUnit) -> Result<Unit> {
        unit.code = normalize_code(&unit.code);
        unit.name = unit.name.trim().to_string();
        unit.valuation_unit_code = unit
            .valuation_unit_code
            .as_deref()
            .map(normalize_code)
            .filter(|code| !code.is_empty());
        validate_unit_shape(&unit)?;
        let target_exists = match unit.valuation_unit_code.as_deref() {
            Some(target) => self.repository.get(target).await?.is_some(),
            None => true,
        };
        validate_unit_target(&unit, target_exists)?;
        let created = self.repository.create(unit).await?;
        if created.kind != UnitKind::Fiat {
            if let Some(target) = created.valuation_unit_code.as_deref() {
                self.fx_service
                    .register_currency_pair_manual(&created.code, target)
                    .await?;
            }
        }
        Ok(created)
    }

    pub async fn create_valuation(&self, mut valuation: NewUnitValuation) -> Result<UnitValuation> {
        valuation.from_unit_code = normalize_code(&valuation.from_unit_code);
        valuation.to_unit_code = normalize_code(&valuation.to_unit_code);
        validate_valuation_shape(&valuation)?;
        let endpoints_exist = self
            .repository
            .get(&valuation.from_unit_code)
            .await?
            .is_some()
            && self
                .repository
                .get(&valuation.to_unit_code)
                .await?
                .is_some();
        validate_valuation_endpoints(endpoints_exist)?;
        let stored = self.repository.create_valuation(valuation).await?;
        self.fx_service
            .add_exchange_rate(NewExchangeRate {
                from_currency: stored.from_unit_code.clone(),
                to_currency: stored.to_unit_code.clone(),
                rate: stored.rate,
                // Unit provenance remains in unit_valuations. The FX service
                // uses MANUAL here so the effective-dated value is persisted
                // as a quote and becomes available to its conversion graph.
                source: "MANUAL".to_string(),
                effective_at: Some(stored.effective_at),
            })
            .await?;
        Ok(stored)
    }
}

fn validate_unit_shape(unit: &NewUnit) -> Result<()> {
    if !is_valid_unit_code(&unit.code) {
        return Err(invalid(
            "unit code must be 1-16 ASCII letters, digits, '_' or '-'",
        ));
    }
    if unit.name.is_empty() {
        return Err(invalid("unit name cannot be blank"));
    }
    if unit.decimal_places > 12 {
        return Err(invalid("unit decimal places cannot exceed 12"));
    }
    if unit.valuation_unit_code.as_deref() == Some(unit.code.as_str()) {
        return Err(invalid("a unit cannot use itself as its valuation unit"));
    }
    Ok(())
}

fn validate_unit_target(unit: &NewUnit, target_exists: bool) -> Result<()> {
    if unit.valuation_unit_code.is_some() && !target_exists {
        return Err(invalid("valuation unit does not exist"));
    }
    Ok(())
}

fn validate_valuation_shape(valuation: &NewUnitValuation) -> Result<()> {
    if valuation.rate <= Decimal::ZERO {
        return Err(invalid("unit valuation rate must be positive"));
    }
    if valuation.from_unit_code == valuation.to_unit_code {
        return Err(invalid("unit valuation endpoints must differ"));
    }
    Ok(())
}

fn validate_valuation_endpoints(endpoints_exist: bool) -> Result<()> {
    if !endpoints_exist {
        return Err(invalid("unit valuation references an unknown unit"));
    }
    Ok(())
}

pub fn is_valid_unit_code(code: &str) -> bool {
    (1..=16).contains(&code.len())
        && code
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn normalize_code(code: &str) -> String {
    code.trim().to_ascii_uppercase()
}

fn invalid(message: &str) -> Error {
    Error::Validation(ValidationError::InvalidInput(message.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    use crate::units::{UnitKind, UnitValuationSource};

    #[test]
    fn accepts_representative_custom_unit_codes() {
        assert!(is_valid_unit_code("GC"));
        assert!(is_valid_unit_code("POINT"));
        assert!(is_valid_unit_code("STORE_CREDIT"));
        assert!(!is_valid_unit_code(""));
        assert!(!is_valid_unit_code("NOT A UNIT"));
    }

    #[test]
    fn unit_validation_rejects_self_reference_and_unknown_target() {
        let unit = NewUnit {
            code: "POINT".to_string(),
            name: "Points".to_string(),
            symbol: Some("pt".to_string()),
            kind: UnitKind::Reward,
            decimal_places: 4,
            valuation_unit_code: Some("POINT".to_string()),
            include_in_net_worth: false,
        };
        assert!(validate_unit_shape(&unit)
            .unwrap_err()
            .to_string()
            .contains("cannot use itself"));

        let mut unit = unit;
        unit.valuation_unit_code = Some("CAD".to_string());
        assert!(validate_unit_shape(&unit).is_ok());
        assert!(validate_unit_target(&unit, false)
            .unwrap_err()
            .to_string()
            .contains("does not exist"));
    }

    #[test]
    fn valuation_validation_rejects_non_positive_self_and_unknown_endpoints() {
        let mut valuation = NewUnitValuation {
            id: None,
            from_unit_code: "POINT".to_string(),
            to_unit_code: "CAD".to_string(),
            rate: Decimal::ZERO,
            effective_at: Utc::now(),
            source: UnitValuationSource::Manual,
            source_record_id: None,
        };
        assert!(validate_valuation_shape(&valuation)
            .unwrap_err()
            .to_string()
            .contains("positive"));

        valuation.rate = Decimal::ONE;
        valuation.to_unit_code = "POINT".to_string();
        assert!(validate_valuation_shape(&valuation)
            .unwrap_err()
            .to_string()
            .contains("endpoints must differ"));

        valuation.to_unit_code = "CAD".to_string();
        assert!(validate_valuation_shape(&valuation).is_ok());
        assert!(validate_valuation_endpoints(false)
            .unwrap_err()
            .to_string()
            .contains("unknown unit"));
    }
}
