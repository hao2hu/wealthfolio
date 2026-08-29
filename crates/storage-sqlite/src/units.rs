use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::db::{get_connection, DbPool, WriteHandle};
use crate::errors::{IntoCore, StorageError};
use crate::schema::{unit_valuations, units};
use wealthfolio_core::units::{
    NewUnit, NewUnitValuation, Unit, UnitKind, UnitRepositoryTrait, UnitValuation,
    UnitValuationSource,
};
use wealthfolio_core::{Error, Result};

#[derive(Queryable, Selectable, Insertable, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = units)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
struct UnitDb {
    code: String,
    name: String,
    symbol: Option<String>,
    kind: String,
    decimal_places: i32,
    valuation_unit_code: Option<String>,
    include_in_net_worth: bool,
    needs_review: bool,
    archived_at: Option<String>,
    created_at: String,
    updated_at: String,
}

impl crate::sync::SyncOutboxModel for UnitDb {
    const ENTITY: wealthfolio_core::sync::SyncEntity = wealthfolio_core::sync::SyncEntity::Unit;
    fn sync_entity_id(&self) -> &str {
        &self.code
    }
}

#[derive(Queryable, Selectable, Insertable, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = unit_valuations)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
struct UnitValuationDb {
    id: String,
    from_unit_code: String,
    to_unit_code: String,
    rate: String,
    effective_at: String,
    source: String,
    source_record_id: Option<String>,
    created_at: String,
    updated_at: String,
}

impl crate::sync::SyncOutboxModel for UnitValuationDb {
    const ENTITY: wealthfolio_core::sync::SyncEntity =
        wealthfolio_core::sync::SyncEntity::UnitValuation;
    fn sync_entity_id(&self) -> &str {
        &self.id
    }
}

pub struct UnitRepository {
    pool: Arc<DbPool>,
    writer: WriteHandle,
}

impl UnitRepository {
    pub fn new(pool: Arc<DbPool>, writer: WriteHandle) -> Self {
        Self { pool, writer }
    }
}

#[async_trait]
impl UnitRepositoryTrait for UnitRepository {
    async fn list(&self, include_archived: bool) -> Result<Vec<Unit>> {
        let mut conn = get_connection(&self.pool)?;
        let mut query = units::table.into_boxed();
        if !include_archived {
            query = query.filter(units::archived_at.is_null());
        }
        query
            .order(units::code.asc())
            .select(UnitDb::as_select())
            .load::<UnitDb>(&mut conn)
            .into_core()?
            .into_iter()
            .map(unit_from_db)
            .collect()
    }

    async fn get(&self, code: &str) -> Result<Option<Unit>> {
        let mut conn = get_connection(&self.pool)?;
        units::table
            .find(code)
            .select(UnitDb::as_select())
            .first::<UnitDb>(&mut conn)
            .optional()
            .into_core()?
            .map(unit_from_db)
            .transpose()
    }

    async fn create(&self, unit: NewUnit) -> Result<Unit> {
        let now = Utc::now().to_rfc3339();
        let row = UnitDb {
            code: unit.code,
            name: unit.name,
            symbol: unit.symbol,
            kind: unit.kind.as_str().to_string(),
            decimal_places: i32::from(unit.decimal_places),
            valuation_unit_code: unit.valuation_unit_code,
            include_in_net_worth: unit.include_in_net_worth,
            needs_review: false,
            archived_at: None,
            created_at: now.clone(),
            updated_at: now,
        };
        let stored = self
            .writer
            .exec_tx(move |tx| {
                diesel::insert_into(units::table)
                    .values(&row)
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                tx.insert(&row)?;
                Ok(row)
            })
            .await?;
        unit_from_db(stored)
    }

    async fn create_valuation(&self, valuation: NewUnitValuation) -> Result<UnitValuation> {
        let now = Utc::now().to_rfc3339();
        let row = UnitValuationDb {
            id: valuation
                .id
                .unwrap_or_else(|| uuid::Uuid::now_v7().to_string()),
            from_unit_code: valuation.from_unit_code,
            to_unit_code: valuation.to_unit_code,
            rate: valuation.rate.to_string(),
            effective_at: valuation.effective_at.to_rfc3339(),
            source: valuation.source.as_str().to_string(),
            source_record_id: valuation.source_record_id,
            created_at: now.clone(),
            updated_at: now,
        };
        let stored = self
            .writer
            .exec_tx(move |tx| {
                diesel::insert_into(unit_valuations::table)
                    .values(&row)
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                tx.insert(&row)?;
                Ok(row)
            })
            .await?;
        valuation_from_db(stored)
    }

    async fn list_all_valuations(&self) -> Result<Vec<UnitValuation>> {
        let mut conn = get_connection(&self.pool)?;
        unit_valuations::table
            .order((
                unit_valuations::from_unit_code.asc(),
                unit_valuations::to_unit_code.asc(),
                unit_valuations::effective_at.desc(),
                unit_valuations::id.asc(),
            ))
            .select(UnitValuationDb::as_select())
            .load::<UnitValuationDb>(&mut conn)
            .into_core()?
            .into_iter()
            .map(valuation_from_db)
            .collect()
    }

    async fn list_valuations(
        &self,
        from_unit_code: &str,
        to_unit_code: &str,
    ) -> Result<Vec<UnitValuation>> {
        let mut conn = get_connection(&self.pool)?;
        unit_valuations::table
            .filter(unit_valuations::from_unit_code.eq(from_unit_code))
            .filter(unit_valuations::to_unit_code.eq(to_unit_code))
            .order(unit_valuations::effective_at.desc())
            .select(UnitValuationDb::as_select())
            .load::<UnitValuationDb>(&mut conn)
            .into_core()?
            .into_iter()
            .map(valuation_from_db)
            .collect()
    }
}

fn parse_datetime(value: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|error| Error::Unexpected(format!("invalid unit timestamp: {error}")))
}

fn unit_from_db(row: UnitDb) -> Result<Unit> {
    let kind = match row.kind.as_str() {
        "fiat" => UnitKind::Fiat,
        "custom_currency" => UnitKind::CustomCurrency,
        "reward" => UnitKind::Reward,
        value => return Err(Error::Unexpected(format!("invalid unit kind: {value}"))),
    };
    Ok(Unit {
        code: row.code,
        name: row.name,
        symbol: row.symbol,
        kind,
        decimal_places: u8::try_from(row.decimal_places)
            .map_err(|error| Error::Unexpected(format!("invalid unit precision: {error}")))?,
        valuation_unit_code: row.valuation_unit_code,
        include_in_net_worth: row.include_in_net_worth,
        needs_review: row.needs_review,
        archived_at: row.archived_at.as_deref().map(parse_datetime).transpose()?,
        created_at: parse_datetime(&row.created_at)?,
        updated_at: parse_datetime(&row.updated_at)?,
    })
}

fn valuation_from_db(row: UnitValuationDb) -> Result<UnitValuation> {
    let source = match row.source.as_str() {
        "market" => UnitValuationSource::Market,
        "manual" => UnitValuationSource::Manual,
        "import" => UnitValuationSource::Import,
        value => {
            return Err(Error::Unexpected(format!(
                "invalid unit valuation source: {value}"
            )))
        }
    };
    Ok(UnitValuation {
        id: row.id,
        from_unit_code: row.from_unit_code,
        to_unit_code: row.to_unit_code,
        rate: row
            .rate
            .parse::<Decimal>()
            .map_err(|error| Error::Unexpected(format!("invalid unit valuation rate: {error}")))?,
        effective_at: parse_datetime(&row.effective_at)?,
        source,
        source_record_id: row.source_record_id,
        created_at: parse_datetime(&row.created_at)?,
        updated_at: parse_datetime(&row.updated_at)?,
    })
}
