//! SQLite adapter for canonical spending records.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use wealthfolio_core::sync::SyncEntity;

use crate::activities::ActivityDB;
use crate::db::{get_connection, write_actor::DbWriteTx, DbPool, WriteHandle};
use crate::errors::StorageError;
use crate::schema::{
    spending_merchant_aliases, spending_merchants, spending_record_activities,
    spending_record_links, spending_records,
};
use wealthfolio_spending::records::{
    NewSpendingRecord, SpendingMerchant, SpendingMerchantAlias, SpendingRecord,
    SpendingRecordActivity, SpendingRecordActivityRole, SpendingRecordDetail, SpendingRecordLink,
    SpendingRecordLinkType, SpendingRecordMetadataSource, SpendingRecordRepositoryTrait,
    SpendingRecordReviewState, UpdateSpendingRecord,
};

#[derive(Queryable, Identifiable, Selectable, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = crate::schema::spending_records)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[serde(rename_all = "camelCase")]
pub struct SpendingRecordDB {
    pub id: String,
    pub title: Option<String>,
    pub original_description: Option<String>,
    pub memo: Option<String>,
    pub occurred_at: String,
    pub source_system: Option<String>,
    pub source_scope: Option<String>,
    pub source_record_id: Option<String>,
    pub import_run_id: Option<String>,
    pub review_state: String,
    pub created_at: String,
    pub updated_at: String,
    pub merchant_id: Option<String>,
}

#[derive(Insertable, Debug, Clone)]
#[diesel(table_name = crate::schema::spending_records)]
struct NewSpendingRecordDB {
    id: String,
    title: Option<String>,
    original_description: Option<String>,
    memo: Option<String>,
    occurred_at: String,
    source_system: Option<String>,
    source_scope: Option<String>,
    source_record_id: Option<String>,
    import_run_id: Option<String>,
    review_state: String,
    created_at: String,
    updated_at: String,
    merchant_id: Option<String>,
}

#[derive(
    Queryable, Identifiable, Associations, Selectable, Serialize, Deserialize, Debug, Clone,
)]
#[diesel(primary_key(activity_id))]
#[diesel(belongs_to(SpendingRecordDB, foreign_key = record_id))]
#[diesel(table_name = crate::schema::spending_record_activities)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[serde(rename_all = "camelCase")]
pub struct SpendingRecordActivityDB {
    pub activity_id: String,
    pub record_id: String,
    pub role: String,
    pub sort_order: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Insertable, Debug, Clone)]
#[diesel(table_name = crate::schema::spending_record_activities)]
struct NewSpendingRecordActivityDB {
    activity_id: String,
    record_id: String,
    role: String,
    sort_order: i32,
    created_at: String,
    updated_at: String,
}

#[derive(Queryable, Identifiable, Selectable, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = crate::schema::spending_merchants)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
struct SpendingMerchantDB {
    id: String,
    canonical_name: String,
    default_category_id: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::spending_merchants)]
struct NewSpendingMerchantDB {
    id: String,
    canonical_name: String,
    default_category_id: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Queryable, Identifiable, Selectable, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = crate::schema::spending_merchant_aliases)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
struct SpendingMerchantAliasDB {
    id: String,
    normalized_alias: String,
    source: String,
    merchant_id: String,
    created_at: String,
    updated_at: String,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::spending_merchant_aliases)]
struct NewSpendingMerchantAliasDB {
    id: String,
    normalized_alias: String,
    source: String,
    merchant_id: String,
    created_at: String,
    updated_at: String,
}

#[derive(Queryable, Identifiable, Selectable, Serialize, Deserialize, Debug, Clone)]
#[diesel(table_name = crate::schema::spending_record_links)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
struct SpendingRecordLinkDB {
    id: String,
    from_record_id: String,
    to_record_id: String,
    relationship_type: String,
    source: String,
    created_at: String,
    updated_at: String,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::spending_record_links)]
struct NewSpendingRecordLinkDB {
    id: String,
    from_record_id: String,
    to_record_id: String,
    relationship_type: String,
    source: String,
    created_at: String,
    updated_at: String,
}

impl crate::sync::SyncOutboxModel for SpendingRecordDB {
    const ENTITY: SyncEntity = SyncEntity::SpendingRecord;

    fn sync_entity_id(&self) -> &str {
        &self.id
    }
}

impl crate::sync::SyncOutboxModel for SpendingRecordActivityDB {
    const ENTITY: SyncEntity = SyncEntity::SpendingRecordActivity;

    fn sync_entity_id(&self) -> &str {
        &self.activity_id
    }
}

impl crate::sync::SyncOutboxModel for SpendingMerchantDB {
    const ENTITY: SyncEntity = SyncEntity::SpendingMerchant;

    fn sync_entity_id(&self) -> &str {
        &self.id
    }
}

impl crate::sync::SyncOutboxModel for SpendingMerchantAliasDB {
    const ENTITY: SyncEntity = SyncEntity::SpendingMerchantAlias;

    fn sync_entity_id(&self) -> &str {
        &self.id
    }
}

impl crate::sync::SyncOutboxModel for SpendingRecordLinkDB {
    const ENTITY: SyncEntity = SyncEntity::SpendingRecordLink;

    fn sync_entity_id(&self) -> &str {
        &self.id
    }
}

fn parse_datetime(value: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .map(|date| date.with_timezone(&Utc))
        .map_err(|error| anyhow::anyhow!("invalid spending-record timestamp {value}: {error}"))
}

impl TryFrom<SpendingRecordDB> for SpendingRecord {
    type Error = anyhow::Error;

    fn try_from(row: SpendingRecordDB) -> Result<Self> {
        let review_state =
            SpendingRecordReviewState::parse(&row.review_state).ok_or_else(|| {
                anyhow::anyhow!("invalid spending-record review state: {}", row.review_state)
            })?;
        Ok(Self {
            id: row.id,
            title: row.title,
            original_description: row.original_description,
            memo: row.memo,
            occurred_at: parse_datetime(&row.occurred_at)?,
            source_system: row.source_system,
            source_scope: row.source_scope,
            source_record_id: row.source_record_id,
            import_run_id: row.import_run_id,
            review_state,
            created_at: parse_datetime(&row.created_at)?,
            updated_at: parse_datetime(&row.updated_at)?,
            merchant_id: row.merchant_id,
        })
    }
}

impl TryFrom<SpendingRecordActivityDB> for SpendingRecordActivity {
    type Error = anyhow::Error;

    fn try_from(row: SpendingRecordActivityDB) -> Result<Self> {
        let role = SpendingRecordActivityRole::parse(&row.role).ok_or_else(|| {
            anyhow::anyhow!("invalid spending-record activity role: {}", row.role)
        })?;
        Ok(Self {
            activity_id: row.activity_id,
            record_id: row.record_id,
            role,
            sort_order: row.sort_order,
            created_at: parse_datetime(&row.created_at)?,
            updated_at: parse_datetime(&row.updated_at)?,
        })
    }
}

impl TryFrom<SpendingMerchantDB> for SpendingMerchant {
    type Error = anyhow::Error;

    fn try_from(row: SpendingMerchantDB) -> Result<Self> {
        Ok(Self {
            id: row.id,
            canonical_name: row.canonical_name,
            default_category_id: row.default_category_id,
            created_at: parse_datetime(&row.created_at)?,
            updated_at: parse_datetime(&row.updated_at)?,
        })
    }
}

impl TryFrom<SpendingMerchantAliasDB> for SpendingMerchantAlias {
    type Error = anyhow::Error;

    fn try_from(row: SpendingMerchantAliasDB) -> Result<Self> {
        let source = SpendingRecordMetadataSource::parse(&row.source)
            .ok_or_else(|| anyhow::anyhow!("invalid spending metadata source: {}", row.source))?;
        Ok(Self {
            id: row.id,
            normalized_alias: row.normalized_alias,
            source,
            merchant_id: row.merchant_id,
            created_at: parse_datetime(&row.created_at)?,
            updated_at: parse_datetime(&row.updated_at)?,
        })
    }
}

impl TryFrom<SpendingRecordLinkDB> for SpendingRecordLink {
    type Error = anyhow::Error;

    fn try_from(row: SpendingRecordLinkDB) -> Result<Self> {
        let relationship_type =
            SpendingRecordLinkType::parse(&row.relationship_type).ok_or_else(|| {
                anyhow::anyhow!("invalid spending record link: {}", row.relationship_type)
            })?;
        let source = SpendingRecordMetadataSource::parse(&row.source)
            .ok_or_else(|| anyhow::anyhow!("invalid spending metadata source: {}", row.source))?;
        Ok(Self {
            id: row.id,
            from_record_id: row.from_record_id,
            to_record_id: row.to_record_id,
            relationship_type,
            source,
            created_at: parse_datetime(&row.created_at)?,
            updated_at: parse_datetime(&row.updated_at)?,
        })
    }
}

pub struct SpendingRecordRepository {
    pool: Arc<DbPool>,
    writer: WriteHandle,
}

impl SpendingRecordRepository {
    pub fn new(pool: Arc<DbPool>, writer: WriteHandle) -> Self {
        Self { pool, writer }
    }
}

fn load_details(
    conn: &mut SqliteConnection,
    record_rows: Vec<SpendingRecordDB>,
) -> Result<Vec<SpendingRecordDetail>> {
    if record_rows.is_empty() {
        return Ok(Vec::new());
    }
    let record_ids = record_rows
        .iter()
        .map(|record| record.id.clone())
        .collect::<Vec<_>>();
    let merchant_ids = record_rows
        .iter()
        .filter_map(|record| record.merchant_id.clone())
        .collect::<HashSet<_>>();
    let merchants = if merchant_ids.is_empty() {
        Vec::new()
    } else {
        spending_merchants::table
            .filter(spending_merchants::id.eq_any(merchant_ids))
            .load::<SpendingMerchantDB>(conn)
            .map_err(StorageError::from)?
    };
    let mut merchants_by_id = merchants
        .into_iter()
        .map(SpendingMerchant::try_from)
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .map(|merchant| (merchant.id.clone(), merchant))
        .collect::<HashMap<_, _>>();
    let membership_rows = spending_record_activities::table
        .filter(spending_record_activities::record_id.eq_any(&record_ids))
        .order((
            spending_record_activities::record_id.asc(),
            spending_record_activities::sort_order.asc(),
            spending_record_activities::activity_id.asc(),
        ))
        .load::<SpendingRecordActivityDB>(conn)
        .map_err(StorageError::from)?;

    let mut memberships_by_record: HashMap<String, Vec<SpendingRecordActivity>> = HashMap::new();
    for membership in membership_rows {
        let membership = SpendingRecordActivity::try_from(membership)?;
        memberships_by_record
            .entry(membership.record_id.clone())
            .or_default()
            .push(membership);
    }

    record_rows
        .into_iter()
        .map(|record| {
            let record = SpendingRecord::try_from(record)?;
            let activities = memberships_by_record.remove(&record.id).unwrap_or_default();
            let merchant = record
                .merchant_id
                .as_ref()
                .and_then(|merchant_id| merchants_by_id.remove(merchant_id));
            Ok(SpendingRecordDetail {
                record,
                activities,
                merchant,
            })
        })
        .collect()
}

fn create_record_tx(
    tx: &mut DbWriteTx<'_>,
    new_record: NewSpendingRecord,
) -> wealthfolio_core::Result<String> {
    let now = Utc::now().to_rfc3339();
    let record_id = new_record.id.unwrap_or_else(|| Uuid::now_v7().to_string());
    let activity_ids = new_record
        .activities
        .iter()
        .map(|membership| membership.activity_id.clone())
        .collect::<Vec<_>>();
    let existing_memberships = spending_record_activities::table
        .filter(spending_record_activities::activity_id.eq_any(&activity_ids))
        .select((
            spending_record_activities::activity_id,
            spending_record_activities::record_id,
        ))
        .load::<(String, String)>(tx.conn())
        .map_err(StorageError::from)?;
    if let Some((activity_id, existing_record_id)) = existing_memberships
        .iter()
        .find(|row| row.1 != format!("spending-record:{}", row.0) && row.1 != record_id)
    {
        return Err(wealthfolio_core::Error::ConstraintViolation(format!(
            "activity {activity_id} already belongs to composite spending record {existing_record_id}"
        )));
    }
    let record_row = NewSpendingRecordDB {
        id: record_id.clone(),
        title: new_record.title,
        original_description: new_record.original_description,
        memo: new_record.memo,
        occurred_at: new_record.occurred_at.to_rfc3339(),
        source_system: new_record.source_system,
        source_scope: new_record.source_scope,
        source_record_id: new_record.source_record_id,
        import_run_id: new_record.import_run_id,
        review_state: new_record.review_state.as_str().to_string(),
        created_at: now.clone(),
        updated_at: now.clone(),
        merchant_id: new_record.merchant_id,
    };
    diesel::insert_into(spending_records::table)
        .values(&record_row)
        .execute(tx.conn())
        .map_err(StorageError::from)?;

    diesel::delete(
        spending_record_activities::table
            .filter(spending_record_activities::activity_id.eq_any(&activity_ids)),
    )
    .execute(tx.conn())
    .map_err(StorageError::from)?;

    for (index, membership) in new_record.activities.into_iter().enumerate() {
        let membership_row = NewSpendingRecordActivityDB {
            activity_id: membership.activity_id,
            record_id: record_id.clone(),
            role: membership.role.as_str().to_string(),
            sort_order: membership.sort_order.unwrap_or(index as i32),
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        diesel::insert_into(spending_record_activities::table)
            .values(&membership_row)
            .execute(tx.conn())
            .map_err(StorageError::from)?;
    }

    let record = spending_records::table
        .find(&record_id)
        .first::<SpendingRecordDB>(tx.conn())
        .map_err(StorageError::from)?;
    tx.insert(&record)?;
    let memberships = spending_record_activities::table
        .filter(spending_record_activities::record_id.eq(&record_id))
        .load::<SpendingRecordActivityDB>(tx.conn())
        .map_err(StorageError::from)?;
    for membership in memberships {
        tx.update(&membership)?;
    }

    Ok(record_id)
}

fn activity_role(activity: &ActivityDB) -> &'static str {
    match activity
        .activity_type_override
        .as_deref()
        .unwrap_or(&activity.activity_type)
        .to_ascii_uppercase()
        .as_str()
    {
        "DEPOSIT" | "INTEREST" | "CREDIT" => "receipt",
        "TRANSFER_IN" => "transfer_in",
        "TRANSFER_OUT" => "transfer_out",
        "FEE" => "fee",
        "TAX" => "tax",
        _ => "payment",
    }
}

fn insert_singleton_record_tx(tx: &mut DbWriteTx<'_>, activity: &ActivityDB) -> Result<()> {
    let record_id = format!("spending-record:{}", activity.id);
    diesel::insert_into(spending_records::table)
        .values(NewSpendingRecordDB {
            id: record_id.clone(),
            title: None,
            original_description: activity.notes.clone(),
            memo: None,
            occurred_at: activity.activity_date.clone(),
            source_system: activity.source_system.clone(),
            source_scope: Some(activity.account_id.clone()),
            source_record_id: activity.source_record_id.clone(),
            import_run_id: activity.import_run_id.clone(),
            review_state: if activity.needs_review == 1 {
                "needs_review".to_string()
            } else {
                "confirmed".to_string()
            },
            created_at: activity.created_at.clone(),
            updated_at: activity.updated_at.clone(),
            merchant_id: None,
        })
        .on_conflict_do_nothing()
        .execute(tx.conn())
        .map_err(StorageError::from)?;
    diesel::insert_into(spending_record_activities::table)
        .values(NewSpendingRecordActivityDB {
            activity_id: activity.id.clone(),
            record_id,
            role: activity_role(activity).to_string(),
            sort_order: 0,
            created_at: activity.created_at.clone(),
            updated_at: activity.updated_at.clone(),
        })
        .on_conflict_do_nothing()
        .execute(tx.conn())
        .map_err(StorageError::from)?;
    Ok(())
}

pub(crate) fn group_transfer_pair_tx(
    tx: &mut DbWriteTx<'_>,
    transfer_in: &ActivityDB,
    transfer_out: &ActivityDB,
) -> Result<()> {
    let group_id = transfer_in
        .source_group_id
        .as_deref()
        .filter(|group_id| transfer_out.source_group_id.as_deref() == Some(*group_id))
        .ok_or_else(|| anyhow::anyhow!("transfer pair must have one shared source group"))?;
    let record_id = format!("spending-record:transfer:{group_id}");
    let occurred_at =
        std::cmp::min(&transfer_in.activity_date, &transfer_out.activity_date).clone();
    let created_at = std::cmp::min(&transfer_in.created_at, &transfer_out.created_at).clone();
    let updated_at = std::cmp::max(&transfer_in.updated_at, &transfer_out.updated_at).clone();
    let source_system = if transfer_in.source_system == transfer_out.source_system {
        transfer_in.source_system.clone()
    } else {
        None
    };
    let import_run_id = if transfer_in.import_run_id == transfer_out.import_run_id {
        transfer_in.import_run_id.clone()
    } else {
        None
    };

    diesel::insert_into(spending_records::table)
        .values(NewSpendingRecordDB {
            id: record_id.clone(),
            title: None,
            original_description: transfer_out
                .notes
                .clone()
                .or_else(|| transfer_in.notes.clone()),
            memo: None,
            occurred_at,
            source_system,
            source_scope: Some("transfer-group".to_string()),
            source_record_id: Some(group_id.to_string()),
            import_run_id,
            review_state: if transfer_in.needs_review == 1 || transfer_out.needs_review == 1 {
                "needs_review".to_string()
            } else {
                "confirmed".to_string()
            },
            created_at: created_at.clone(),
            updated_at: updated_at.clone(),
            merchant_id: None,
        })
        .on_conflict_do_nothing()
        .execute(tx.conn())
        .map_err(StorageError::from)?;

    diesel::delete(
        spending_record_activities::table.filter(
            spending_record_activities::activity_id
                .eq_any([transfer_out.id.as_str(), transfer_in.id.as_str()])
                .and(spending_record_activities::record_id.ne(&record_id)),
        ),
    )
    .execute(tx.conn())
    .map_err(StorageError::from)?;

    for (activity, role, sort_order) in [
        (transfer_out, "transfer_out", 0),
        (transfer_in, "transfer_in", 1),
    ] {
        diesel::insert_into(spending_record_activities::table)
            .values(NewSpendingRecordActivityDB {
                activity_id: activity.id.clone(),
                record_id: record_id.clone(),
                role: role.to_string(),
                sort_order,
                created_at: created_at.clone(),
                updated_at: updated_at.clone(),
            })
            .on_conflict_do_nothing()
            .execute(tx.conn())
            .map_err(StorageError::from)?;
    }
    let record = spending_records::table
        .find(&record_id)
        .first::<SpendingRecordDB>(tx.conn())
        .map_err(StorageError::from)?;
    tx.update(&record)?;
    let memberships = spending_record_activities::table
        .filter(
            spending_record_activities::activity_id
                .eq_any([transfer_out.id.as_str(), transfer_in.id.as_str()]),
        )
        .load::<SpendingRecordActivityDB>(tx.conn())
        .map_err(StorageError::from)?;
    for membership in memberships {
        tx.update(&membership)?;
    }
    Ok(())
}

pub(crate) fn split_transfer_pair_tx(
    tx: &mut DbWriteTx<'_>,
    group_id: &str,
    transfer_in: &ActivityDB,
    transfer_out: &ActivityDB,
) -> Result<()> {
    let record_id = format!("spending-record:transfer:{group_id}");
    diesel::delete(
        spending_record_activities::table
            .filter(spending_record_activities::record_id.eq(record_id)),
    )
    .execute(tx.conn())
    .map_err(StorageError::from)?;
    insert_singleton_record_tx(tx, transfer_in)?;
    insert_singleton_record_tx(tx, transfer_out)?;
    for activity in [transfer_in, transfer_out] {
        let record = spending_records::table
            .find(format!("spending-record:{}", activity.id))
            .first::<SpendingRecordDB>(tx.conn())
            .map_err(StorageError::from)?;
        tx.update(&record)?;
        let membership = spending_record_activities::table
            .find(&activity.id)
            .first::<SpendingRecordActivityDB>(tx.conn())
            .map_err(StorageError::from)?;
        tx.update(&membership)?;
    }
    Ok(())
}

const BACKFILL_RECORDS_SQL: &str = r#"
INSERT OR IGNORE INTO spending_records (
    id, title, original_description, memo, occurred_at, source_system,
    source_scope, source_record_id, import_run_id, review_state, created_at, updated_at
)
SELECT
    'spending-record:' || a.id, NULL, a.notes, NULL, a.activity_date,
    a.source_system, a.account_id, a.source_record_id, a.import_run_id,
    CASE WHEN a.needs_review = 1 THEN 'needs_review' ELSE 'confirmed' END,
    a.created_at, a.updated_at
FROM activities a
JOIN accounts account ON account.id = a.account_id
LEFT JOIN spending_record_activities membership ON membership.activity_id = a.id
WHERE membership.activity_id IS NULL
  AND UPPER(account.account_type) IN ('CASH', 'CREDIT_CARD')
  AND UPPER(COALESCE(a.activity_type_override, a.activity_type)) IN (
      'DEPOSIT', 'WITHDRAWAL', 'TRANSFER_IN', 'TRANSFER_OUT',
      'FEE', 'TAX', 'INTEREST', 'CREDIT'
  )
"#;

const BACKFILL_MEMBERSHIPS_SQL: &str = r#"
INSERT OR IGNORE INTO spending_record_activities (
    activity_id, record_id, role, sort_order, created_at, updated_at
)
SELECT
    a.id,
    'spending-record:' || a.id,
    CASE UPPER(COALESCE(a.activity_type_override, a.activity_type))
        WHEN 'DEPOSIT' THEN 'receipt'
        WHEN 'INTEREST' THEN 'receipt'
        WHEN 'CREDIT' THEN 'receipt'
        WHEN 'TRANSFER_IN' THEN 'transfer_in'
        WHEN 'TRANSFER_OUT' THEN 'transfer_out'
        WHEN 'FEE' THEN 'fee'
        WHEN 'TAX' THEN 'tax'
        ELSE 'payment'
    END,
    0,
    a.created_at,
    a.updated_at
FROM activities a
JOIN spending_records record ON record.id = 'spending-record:' || a.id
LEFT JOIN spending_record_activities membership ON membership.activity_id = a.id
WHERE membership.activity_id IS NULL
"#;

#[async_trait]
impl SpendingRecordRepositoryTrait for SpendingRecordRepository {
    async fn get(&self, id: &str) -> Result<Option<SpendingRecordDetail>> {
        let mut conn = get_connection(&self.pool).map_err(|error| anyhow::anyhow!(error))?;
        let record = spending_records::table
            .find(id)
            .first::<SpendingRecordDB>(&mut conn)
            .optional()
            .map_err(StorageError::from)?;
        let Some(record) = record else {
            return Ok(None);
        };
        Ok(load_details(&mut conn, vec![record])?.into_iter().next())
    }

    async fn list_for_activity_ids(
        &self,
        activity_ids: &[String],
    ) -> Result<Vec<SpendingRecordDetail>> {
        if activity_ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut conn = get_connection(&self.pool).map_err(|error| anyhow::anyhow!(error))?;
        let record_ids = spending_record_activities::table
            .filter(spending_record_activities::activity_id.eq_any(activity_ids))
            .select(spending_record_activities::record_id)
            .distinct()
            .load::<String>(&mut conn)
            .map_err(StorageError::from)?;
        let records = spending_records::table
            .filter(spending_records::id.eq_any(record_ids))
            .order((
                spending_records::occurred_at.desc(),
                spending_records::id.asc(),
            ))
            .load::<SpendingRecordDB>(&mut conn)
            .map_err(StorageError::from)?;
        load_details(&mut conn, records)
    }

    async fn create(&self, record: NewSpendingRecord) -> Result<SpendingRecordDetail> {
        let record_id = self
            .writer
            .exec_tx(move |tx| create_record_tx(tx, record))
            .await
            .map_err(|error| anyhow::anyhow!(error))?;
        self.get(&record_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("created spending record was not found: {record_id}"))
    }

    async fn update(
        &self,
        id: String,
        update: UpdateSpendingRecord,
    ) -> Result<SpendingRecordDetail> {
        let lookup_id = id.clone();
        self.writer
            .exec_tx(move |tx| {
                if let Some(title) = update.title {
                    diesel::update(spending_records::table.find(&id))
                        .set(spending_records::title.eq(title))
                        .execute(tx.conn())
                        .map_err(StorageError::from)?;
                }
                if let Some(memo) = update.memo {
                    diesel::update(spending_records::table.find(&id))
                        .set(spending_records::memo.eq(memo))
                        .execute(tx.conn())
                        .map_err(StorageError::from)?;
                }
                if let Some(occurred_at) = update.occurred_at {
                    diesel::update(spending_records::table.find(&id))
                        .set(spending_records::occurred_at.eq(occurred_at.to_rfc3339()))
                        .execute(tx.conn())
                        .map_err(StorageError::from)?;
                }
                if let Some(review_state) = update.review_state {
                    diesel::update(spending_records::table.find(&id))
                        .set(spending_records::review_state.eq(review_state.as_str()))
                        .execute(tx.conn())
                        .map_err(StorageError::from)?;
                }
                diesel::update(spending_records::table.find(&id))
                    .set(spending_records::updated_at.eq(Utc::now().to_rfc3339()))
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                let stored = spending_records::table
                    .find(&id)
                    .first::<SpendingRecordDB>(tx.conn())
                    .map_err(StorageError::from)?;
                tx.update(&stored)?;
                Ok(())
            })
            .await
            .map_err(|error| anyhow::anyhow!(error))?;
        self.get(&lookup_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("spending record was not found: {lookup_id}"))
    }

    async fn backfill_unassigned(&self) -> Result<usize> {
        self.writer
            .exec(move |conn| {
                let inserted = diesel::sql_query(BACKFILL_RECORDS_SQL)
                    .execute(conn)
                    .map_err(StorageError::from)?;
                diesel::sql_query(BACKFILL_MEMBERSHIPS_SQL)
                    .execute(conn)
                    .map_err(StorageError::from)?;
                Ok(inserted)
            })
            .await
            .map_err(|error| anyhow::anyhow!(error))
    }

    async fn create_merchant(
        &self,
        canonical_name: String,
        default_category_id: Option<String>,
    ) -> Result<SpendingMerchant> {
        let row = self
            .writer
            .exec_tx(move |tx| {
                if let Some(existing) = spending_merchants::table
                    .load::<SpendingMerchantDB>(tx.conn())
                    .map_err(StorageError::from)?
                    .into_iter()
                    .find(|merchant| {
                        merchant
                            .canonical_name
                            .eq_ignore_ascii_case(&canonical_name)
                    })
                {
                    return Ok(existing);
                }
                let now = Utc::now().to_rfc3339();
                let row = NewSpendingMerchantDB {
                    id: Uuid::now_v7().to_string(),
                    canonical_name,
                    default_category_id,
                    created_at: now.clone(),
                    updated_at: now,
                };
                diesel::insert_into(spending_merchants::table)
                    .values(&row)
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                let stored = spending_merchants::table
                    .find(&row.id)
                    .first::<SpendingMerchantDB>(tx.conn())
                    .map_err(StorageError::from)?;
                tx.insert(&stored)?;
                Ok(stored)
            })
            .await
            .map_err(|error| anyhow::anyhow!(error))?;
        SpendingMerchant::try_from(row)
    }

    async fn list_merchants(&self) -> Result<Vec<SpendingMerchant>> {
        let rows = self
            .writer
            .exec(|conn| {
                Ok(spending_merchants::table
                    .order(spending_merchants::canonical_name.asc())
                    .load::<SpendingMerchantDB>(conn)
                    .map_err(StorageError::from)?)
            })
            .await
            .map_err(|error| anyhow::anyhow!(error))?;
        rows.into_iter().map(SpendingMerchant::try_from).collect()
    }

    async fn add_merchant_alias(
        &self,
        merchant_id: String,
        normalized_alias: String,
        source: SpendingRecordMetadataSource,
    ) -> Result<SpendingMerchantAlias> {
        let row = self
            .writer
            .exec_tx(move |tx| {
                let now = Utc::now().to_rfc3339();
                let row = NewSpendingMerchantAliasDB {
                    id: Uuid::now_v7().to_string(),
                    normalized_alias,
                    source: source.as_str().to_string(),
                    merchant_id,
                    created_at: now.clone(),
                    updated_at: now,
                };
                diesel::insert_into(spending_merchant_aliases::table)
                    .values(&row)
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                let stored = spending_merchant_aliases::table
                    .find(&row.id)
                    .first::<SpendingMerchantAliasDB>(tx.conn())
                    .map_err(StorageError::from)?;
                tx.insert(&stored)?;
                Ok(stored)
            })
            .await
            .map_err(|error| anyhow::anyhow!(error))?;
        SpendingMerchantAlias::try_from(row)
    }

    async fn set_merchant(
        &self,
        record_id: String,
        merchant_id: Option<String>,
    ) -> Result<SpendingRecordDetail> {
        let lookup_id = record_id.clone();
        self.writer
            .exec_tx(move |tx| {
                diesel::update(spending_records::table.find(&record_id))
                    .set((
                        spending_records::merchant_id.eq(merchant_id),
                        spending_records::updated_at.eq(Utc::now().to_rfc3339()),
                    ))
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                let stored = spending_records::table
                    .find(&record_id)
                    .first::<SpendingRecordDB>(tx.conn())
                    .map_err(StorageError::from)?;
                tx.update(&stored)?;
                Ok(())
            })
            .await
            .map_err(|error| anyhow::anyhow!(error))?;
        self.get(&lookup_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("spending record was not found: {lookup_id}"))
    }

    async fn create_link(
        &self,
        from_record_id: String,
        to_record_id: String,
        relationship_type: SpendingRecordLinkType,
        source: SpendingRecordMetadataSource,
    ) -> Result<SpendingRecordLink> {
        let row = self
            .writer
            .exec_tx(move |tx| {
                let now = Utc::now().to_rfc3339();
                let row = NewSpendingRecordLinkDB {
                    id: Uuid::now_v7().to_string(),
                    from_record_id,
                    to_record_id,
                    relationship_type: relationship_type.as_str().to_string(),
                    source: source.as_str().to_string(),
                    created_at: now.clone(),
                    updated_at: now,
                };
                diesel::insert_into(spending_record_links::table)
                    .values(&row)
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                let stored = spending_record_links::table
                    .find(&row.id)
                    .first::<SpendingRecordLinkDB>(tx.conn())
                    .map_err(StorageError::from)?;
                tx.insert(&stored)?;
                Ok(stored)
            })
            .await
            .map_err(|error| anyhow::anyhow!(error))?;
        SpendingRecordLink::try_from(row)
    }

    async fn delete_link(&self, id: &str) -> Result<()> {
        let id = id.to_string();
        self.writer
            .exec_tx(move |tx| {
                let existing = spending_record_links::table
                    .find(&id)
                    .first::<SpendingRecordLinkDB>(tx.conn())
                    .optional()
                    .map_err(StorageError::from)?;
                diesel::delete(spending_record_links::table.find(id))
                    .execute(tx.conn())
                    .map_err(StorageError::from)?;
                if let Some(existing) = existing {
                    tx.delete_model(&existing);
                }
                Ok(())
            })
            .await
            .map_err(|error| anyhow::anyhow!(error))
    }

    async fn list_links(&self, record_id: &str) -> Result<Vec<SpendingRecordLink>> {
        let mut conn = get_connection(&self.pool).map_err(|error| anyhow::anyhow!(error))?;
        spending_record_links::table
            .filter(
                spending_record_links::from_record_id
                    .eq(record_id)
                    .or(spending_record_links::to_record_id.eq(record_id)),
            )
            .order(spending_record_links::created_at.asc())
            .load::<SpendingRecordLinkDB>(&mut conn)
            .map_err(StorageError::from)?
            .into_iter()
            .map(SpendingRecordLink::try_from)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{create_pool, get_connection, init, run_migrations, write_actor::spawn_writer};
    use crate::schema::activities;
    use diesel::connection::SimpleConnection;
    use diesel::sql_query;
    use tempfile::tempdir;
    use wealthfolio_core::activities::ActivityRepositoryTrait;
    use wealthfolio_spending::records::{
        NewSpendingRecordActivity, SpendingRecordActivityRole, SpendingRecordLinkType,
        SpendingRecordMetadataSource, SpendingRecordReviewState, SpendingRecordService,
        UpdateSpendingRecord,
    };

    fn setup_db() -> (Arc<DbPool>, WriteHandle) {
        std::env::set_var("CONNECT_API_URL", "http://test.local");
        let app_data = tempdir()
            .expect("tempdir")
            .keep()
            .to_string_lossy()
            .to_string();
        let db_path = init(&app_data).expect("init db");
        run_migrations(&db_path).expect("migrate db");
        let pool = create_pool(&db_path).expect("create pool");
        let writer = spawn_writer(pool.as_ref().clone()).expect("spawn writer");
        (pool, writer)
    }

    fn insert_account(conn: &mut SqliteConnection, id: &str, account_type: &str) {
        sql_query(format!(
            "INSERT INTO accounts (id, name, account_type, currency, is_default, is_active, \
             created_at, updated_at, is_archived, tracking_mode) VALUES \
             ('{id}', '{id}', '{account_type}', 'CAD', 0, 1, CURRENT_TIMESTAMP, \
              CURRENT_TIMESTAMP, 0, 'portfolio')"
        ))
        .execute(conn)
        .expect("insert account");
    }

    fn insert_activity(
        conn: &mut SqliteConnection,
        id: &str,
        account_id: &str,
        activity_type: &str,
        amount: &str,
    ) {
        sql_query(format!(
            "INSERT INTO activities (id, account_id, activity_type, status, activity_date, \
             amount, currency, notes, is_user_modified, needs_review, created_at, updated_at) \
             VALUES ('{id}', '{account_id}', '{activity_type}', 'POSTED', \
             '2026-08-01T12:00:00Z', '{amount}', 'CAD', 'Representative', 0, 0, \
             '2026-08-01T12:00:00Z', '2026-08-01T12:00:00Z')"
        ))
        .execute(conn)
        .expect("insert activity");
    }

    #[test]
    fn migration_backfills_only_eligible_activities_and_cleans_empty_records() {
        let mut conn = SqliteConnection::establish(":memory:").expect("in-memory database");
        conn.batch_execute(
            r#"
            PRAGMA foreign_keys = ON;
            CREATE TABLE import_runs (id TEXT PRIMARY KEY NOT NULL);
            CREATE TABLE accounts (
                id TEXT PRIMARY KEY NOT NULL,
                account_type TEXT NOT NULL
            );
            CREATE TABLE activities (
                id TEXT PRIMARY KEY NOT NULL,
                account_id TEXT NOT NULL,
                activity_type TEXT NOT NULL,
                activity_type_override TEXT,
                activity_date TEXT NOT NULL,
                amount TEXT,
                currency TEXT NOT NULL,
                notes TEXT,
                source_system TEXT,
                source_record_id TEXT,
                import_run_id TEXT,
                needs_review INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (account_id) REFERENCES accounts(id),
                FOREIGN KEY (import_run_id) REFERENCES import_runs(id)
            );
            INSERT INTO accounts (id, account_type) VALUES
                ('cash', 'CASH'),
                ('brokerage', 'SECURITIES');
            INSERT INTO activities (
                id, account_id, activity_type, activity_date, amount, currency, notes,
                needs_review, created_at, updated_at
            ) VALUES
                ('expense', 'cash', 'WITHDRAWAL', '2026-08-01T12:00:00Z', '42.50', 'CAD',
                 'Representative', 0, '2026-08-01T12:00:00Z', '2026-08-01T12:00:00Z'),
                ('trade', 'brokerage', 'BUY', '2026-08-01T12:00:00Z', '100', 'CAD',
                 'Representative', 0, '2026-08-01T12:00:00Z', '2026-08-01T12:00:00Z');
            "#,
        )
        .expect("pre-migration schema");

        conn.batch_execute(include_str!(
            "../../migrations/2026-08-28-000001_spending_records/up.sql"
        ))
        .expect("spending-record migration");

        let records = spending_records::table
            .count()
            .get_result::<i64>(&mut conn)
            .expect("record count");
        let memberships = spending_record_activities::table
            .select((
                spending_record_activities::activity_id,
                spending_record_activities::role,
            ))
            .load::<(String, String)>(&mut conn)
            .expect("memberships");
        assert_eq!(records, 1);
        assert_eq!(
            memberships,
            vec![("expense".to_string(), "payment".to_string())]
        );
        let financial_inputs = activities::table
            .select((
                activities::id,
                activities::account_id,
                activities::activity_type,
                activities::amount,
                activities::currency,
            ))
            .order(activities::id.asc())
            .load::<(String, String, String, Option<String>, String)>(&mut conn)
            .expect("unchanged activity inputs");
        assert_eq!(
            financial_inputs,
            vec![
                (
                    "expense".to_string(),
                    "cash".to_string(),
                    "WITHDRAWAL".to_string(),
                    Some("42.50".to_string()),
                    "CAD".to_string(),
                ),
                (
                    "trade".to_string(),
                    "brokerage".to_string(),
                    "BUY".to_string(),
                    Some("100".to_string()),
                    "CAD".to_string(),
                ),
            ]
        );

        diesel::delete(spending_record_activities::table)
            .execute(&mut conn)
            .expect("delete membership");
        let records = spending_records::table
            .count()
            .get_result::<i64>(&mut conn)
            .expect("record count after cleanup");
        assert_eq!(records, 0);
    }

    #[test]
    fn migration_groups_only_valid_existing_transfer_pairs() {
        let mut conn = SqliteConnection::establish(":memory:").expect("in-memory database");
        conn.batch_execute(
            r#"
            PRAGMA foreign_keys = ON;
            CREATE TABLE import_runs (id TEXT PRIMARY KEY NOT NULL);
            CREATE TABLE accounts (
                id TEXT PRIMARY KEY NOT NULL,
                account_type TEXT NOT NULL
            );
            CREATE TABLE activities (
                id TEXT PRIMARY KEY NOT NULL,
                account_id TEXT NOT NULL,
                activity_type TEXT NOT NULL,
                activity_type_override TEXT,
                activity_date TEXT NOT NULL,
                amount TEXT,
                currency TEXT NOT NULL,
                notes TEXT,
                source_system TEXT,
                source_record_id TEXT,
                source_group_id TEXT,
                import_run_id TEXT,
                needs_review INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (account_id) REFERENCES accounts(id),
                FOREIGN KEY (import_run_id) REFERENCES import_runs(id)
            );
            INSERT INTO accounts (id, account_type) VALUES
                ('checking', 'CASH'),
                ('savings', 'CASH');
            INSERT INTO activities (
                id, account_id, activity_type, activity_date, amount, currency,
                source_group_id, needs_review, created_at, updated_at
            ) VALUES
                ('valid-out', 'checking', 'TRANSFER_OUT', '2026-08-01T12:00:00Z',
                 '100', 'CAD', 'valid-group', 0,
                 '2026-08-01T12:00:00Z', '2026-08-01T12:00:00Z'),
                ('valid-in', 'savings', 'TRANSFER_IN', '2026-08-01T12:00:00Z',
                 '100', 'CAD', 'valid-group', 0,
                 '2026-08-01T12:00:00Z', '2026-08-01T12:00:00Z'),
                ('invalid-a', 'checking', 'TRANSFER_OUT', '2026-08-02T12:00:00Z',
                 '50', 'CAD', 'invalid-group', 0,
                 '2026-08-02T12:00:00Z', '2026-08-02T12:00:00Z'),
                ('invalid-b', 'savings', 'TRANSFER_OUT', '2026-08-02T12:00:00Z',
                 '50', 'CAD', 'invalid-group', 0,
                 '2026-08-02T12:00:00Z', '2026-08-02T12:00:00Z');
            "#,
        )
        .expect("pre-migration schema");
        conn.batch_execute(include_str!(
            "../../migrations/2026-08-28-000001_spending_records/up.sql"
        ))
        .expect("spending-record migration");
        conn.batch_execute(include_str!(
            "../../migrations/2026-08-29-000002_group_valid_spending_transfers/up.sql"
        ))
        .expect("transfer grouping migration");

        let memberships = spending_record_activities::table
            .select((
                spending_record_activities::activity_id,
                spending_record_activities::record_id,
            ))
            .order(spending_record_activities::activity_id.asc())
            .load::<(String, String)>(&mut conn)
            .expect("memberships");
        let by_activity = memberships.into_iter().collect::<HashMap<_, _>>();
        assert_eq!(by_activity["valid-in"], by_activity["valid-out"]);
        assert_eq!(
            by_activity["valid-in"],
            "spending-record:transfer:valid-group"
        );
        assert_ne!(by_activity["invalid-a"], by_activity["invalid-b"]);
        assert_eq!(
            spending_records::table
                .count()
                .get_result::<i64>(&mut conn)
                .expect("record count"),
            3
        );
    }

    #[tokio::test]
    async fn backfill_is_scoped_and_idempotent() {
        let (pool, writer) = setup_db();
        {
            let mut conn = get_connection(&pool).expect("connection");
            insert_account(&mut conn, "cash", "CASH");
            insert_account(&mut conn, "brokerage", "SECURITIES");
            insert_activity(&mut conn, "expense", "cash", "WITHDRAWAL", "42.50");
            insert_activity(&mut conn, "trade", "brokerage", "BUY", "100");
            diesel::delete(
                spending_record_activities::table
                    .filter(spending_record_activities::activity_id.eq("expense")),
            )
            .execute(&mut conn)
            .expect("remove generated membership to exercise repair");
        }
        let repository = Arc::new(SpendingRecordRepository::new(pool, writer));
        let service = SpendingRecordService::new(repository.clone());

        assert_eq!(service.backfill_unassigned().await.unwrap(), 1);
        assert_eq!(service.backfill_unassigned().await.unwrap(), 0);

        let expense = repository
            .list_for_activity_ids(&["expense".to_string()])
            .await
            .unwrap();
        assert_eq!(expense.len(), 1);
        assert_eq!(expense[0].record.id, "spending-record:expense");
        assert_eq!(expense[0].activities.len(), 1);
        assert_eq!(
            expense[0].activities[0].role,
            SpendingRecordActivityRole::Payment
        );
        assert!(repository
            .list_for_activity_ids(&["trade".to_string()])
            .await
            .unwrap()
            .is_empty());
    }

    #[tokio::test]
    async fn creates_representative_composite_record() {
        let (pool, writer) = setup_db();
        {
            let mut conn = get_connection(&pool).expect("connection");
            insert_account(&mut conn, "card", "CREDIT_CARD");
            insert_account(&mut conn, "rewards", "CASH");
            insert_activity(&mut conn, "card-leg", "card", "WITHDRAWAL", "80");
            insert_activity(&mut conn, "reward-leg", "rewards", "WITHDRAWAL", "20");
            conn.batch_execute(
                "UPDATE accounts SET currency = 'POINT' WHERE id = 'rewards';
                 UPDATE activities SET currency = 'POINT' WHERE id = 'reward-leg'",
            )
            .expect("set representative reward unit");
        }
        let repository = Arc::new(SpendingRecordRepository::new(pool, writer));
        let service = SpendingRecordService::new(repository.clone());
        let record = service
            .create(NewSpendingRecord {
                id: Some("record-composite".to_string()),
                title: Some("Representative composite payment".to_string()),
                original_description: None,
                memo: None,
                occurred_at: "2026-08-01T12:00:00Z".parse().unwrap(),
                source_system: Some("fixture".to_string()),
                source_scope: Some("representative-household".to_string()),
                source_record_id: Some("composite-1".to_string()),
                import_run_id: None,
                review_state: SpendingRecordReviewState::Confirmed,
                merchant_id: None,
                activities: vec![
                    NewSpendingRecordActivity {
                        activity_id: "card-leg".to_string(),
                        role: SpendingRecordActivityRole::Payment,
                        sort_order: Some(0),
                    },
                    NewSpendingRecordActivity {
                        activity_id: "reward-leg".to_string(),
                        role: SpendingRecordActivityRole::Reward,
                        sort_order: Some(1),
                    },
                ],
            })
            .await
            .unwrap();

        assert_eq!(record.activities.len(), 2);
        assert_eq!(
            record.activities[1].role,
            SpendingRecordActivityRole::Reward
        );
        let mut conn = get_connection(&repository.pool).expect("connection");
        let mut currencies = activities::table
            .filter(activities::id.eq_any(["card-leg", "reward-leg"]))
            .select(activities::currency)
            .load::<String>(&mut conn)
            .expect("composite activity currencies");
        currencies.sort();
        assert_eq!(currencies, vec!["CAD".to_string(), "POINT".to_string()]);
        let entities = crate::schema::sync_outbox::table
            .select(crate::schema::sync_outbox::entity)
            .distinct()
            .load::<String>(&mut conn)
            .expect("sync outbox entities");
        assert!(entities.contains(&"spending_record".to_string()));
        assert!(entities.contains(&"spending_record_activity".to_string()));
        drop(conn);

        let updated = service
            .update(
                "record-composite".to_string(),
                UpdateSpendingRecord {
                    title: Some(Some("  Updated purchase  ".to_string())),
                    memo: Some(Some("  Shared reward redemption  ".to_string())),
                    review_state: Some(SpendingRecordReviewState::NeedsReview),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(updated.record.title.as_deref(), Some("Updated purchase"));
        assert_eq!(
            updated.record.memo.as_deref(),
            Some("Shared reward redemption")
        );
        assert_eq!(
            updated.record.review_state,
            SpendingRecordReviewState::NeedsReview
        );

        let cleared = service
            .update(
                "record-composite".to_string(),
                UpdateSpendingRecord {
                    title: Some(None),
                    memo: Some(Some("   ".to_string())),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(cleared.record.title, None);
        assert_eq!(cleared.record.memo, None);
    }

    #[tokio::test]
    async fn activity_lifecycle_creates_updates_repairs_and_cleans_record() {
        let (pool, _writer) = setup_db();
        let mut conn = get_connection(&pool).expect("connection");
        insert_account(&mut conn, "cash", "CASH");
        insert_activity(&mut conn, "expense", "cash", "WITHDRAWAL", "42.50");

        let initial = spending_records::table
            .find("spending-record:expense")
            .select((
                spending_records::original_description,
                spending_records::review_state,
            ))
            .first::<(Option<String>, String)>(&mut conn)
            .expect("generated record");
        assert_eq!(
            initial,
            (Some("Representative".to_string()), "confirmed".to_string())
        );

        sql_query(
            "UPDATE activities SET activity_type = 'FEE', notes = 'Service fee', \
             needs_review = 1, updated_at = '2026-08-02T12:00:00Z' WHERE id = 'expense'",
        )
        .execute(&mut conn)
        .expect("update activity");
        let updated = spending_record_activities::table
            .inner_join(spending_records::table)
            .filter(spending_record_activities::activity_id.eq("expense"))
            .select((
                spending_record_activities::role,
                spending_records::original_description,
                spending_records::review_state,
            ))
            .first::<(String, Option<String>, String)>(&mut conn)
            .expect("updated record context");
        assert_eq!(
            updated,
            (
                "fee".to_string(),
                Some("Service fee".to_string()),
                "needs_review".to_string()
            )
        );

        sql_query("UPDATE activities SET activity_type = 'BUY' WHERE id = 'expense'")
            .execute(&mut conn)
            .expect("move out of spending scope");
        assert_eq!(
            spending_records::table
                .count()
                .get_result::<i64>(&mut conn)
                .expect("record count"),
            0
        );

        sql_query("UPDATE activities SET activity_type = 'WITHDRAWAL' WHERE id = 'expense'")
            .execute(&mut conn)
            .expect("move back into spending scope");
        assert_eq!(
            spending_records::table
                .count()
                .get_result::<i64>(&mut conn)
                .expect("repaired record count"),
            1
        );

        sql_query("DELETE FROM activities WHERE id = 'expense'")
            .execute(&mut conn)
            .expect("delete activity");
        assert_eq!(
            spending_records::table
                .count()
                .get_result::<i64>(&mut conn)
                .expect("record count after delete"),
            0
        );
    }

    #[tokio::test]
    async fn linking_and_unlinking_transfer_updates_canonical_composition() {
        let (pool, writer) = setup_db();
        {
            let mut conn = get_connection(&pool).expect("connection");
            insert_account(&mut conn, "checking", "CASH");
            insert_account(&mut conn, "savings", "CASH");
            insert_activity(&mut conn, "transfer-out", "checking", "TRANSFER_OUT", "100");
            insert_activity(&mut conn, "transfer-in", "savings", "TRANSFER_IN", "100");
        }

        let activity_repository = crate::activities::ActivityRepository::new(pool.clone(), writer);
        activity_repository
            .link_transfer_activities("transfer-out".to_string(), "transfer-in".to_string())
            .await
            .expect("link transfer");

        let mut conn = get_connection(&pool).expect("connection");
        let linked = spending_record_activities::table
            .filter(spending_record_activities::activity_id.eq_any(["transfer-out", "transfer-in"]))
            .select((
                spending_record_activities::activity_id,
                spending_record_activities::record_id,
                spending_record_activities::role,
            ))
            .order(spending_record_activities::activity_id.asc())
            .load::<(String, String, String)>(&mut conn)
            .expect("linked memberships");
        assert_eq!(linked.len(), 2);
        assert_eq!(linked[0].1, linked[1].1);
        assert!(linked[0].1.starts_with("spending-record:transfer:"));
        assert_eq!(
            linked.iter().map(|row| row.2.as_str()).collect::<Vec<_>>(),
            vec!["transfer_in", "transfer_out"]
        );
        drop(conn);

        activity_repository
            .unlink_transfer_activities("transfer-out".to_string(), "transfer-in".to_string())
            .await
            .expect("unlink transfer");
        let mut conn = get_connection(&pool).expect("connection");
        let unlinked = spending_record_activities::table
            .filter(spending_record_activities::activity_id.eq_any(["transfer-out", "transfer-in"]))
            .select((
                spending_record_activities::activity_id,
                spending_record_activities::record_id,
            ))
            .order(spending_record_activities::activity_id.asc())
            .load::<(String, String)>(&mut conn)
            .expect("unlinked memberships");
        assert_eq!(
            unlinked,
            vec![
                (
                    "transfer-in".to_string(),
                    "spending-record:transfer-in".to_string()
                ),
                (
                    "transfer-out".to_string(),
                    "spending-record:transfer-out".to_string()
                )
            ]
        );
    }

    #[tokio::test]
    async fn merchant_assignment_is_reversible_and_typed_links_are_removable() {
        let (pool, writer) = setup_db();
        {
            let mut conn = get_connection(&pool).expect("connection");
            insert_account(&mut conn, "cash", "CASH");
            insert_activity(&mut conn, "purchase", "cash", "WITHDRAWAL", "25");
            insert_activity(&mut conn, "refund", "cash", "CREDIT", "5");
        }
        let repository = Arc::new(SpendingRecordRepository::new(pool, writer));
        let service = SpendingRecordService::new(repository.clone());
        let merchant = service
            .create_merchant("Sample Shop".to_string(), None)
            .await
            .expect("create merchant");
        let duplicate = service
            .create_merchant(" sample shop ".to_string(), None)
            .await
            .expect("reuse merchant");
        assert_eq!(duplicate.id, merchant.id);
        assert_eq!(
            service.list_merchants().await.expect("list merchants"),
            vec![merchant.clone()]
        );
        let alias = service
            .add_merchant_alias(
                merchant.id.clone(),
                "  SAMPLE   shop #42 ".to_string(),
                SpendingRecordMetadataSource::Manual,
            )
            .await
            .expect("add alias");
        assert_eq!(alias.normalized_alias, "sample shop #42");

        let assigned = service
            .set_merchant(
                "spending-record:purchase".to_string(),
                Some(merchant.id.clone()),
            )
            .await
            .expect("assign merchant");
        assert_eq!(assigned.record.merchant_id, Some(merchant.id));
        let cleared = service
            .set_merchant("spending-record:purchase".to_string(), None)
            .await
            .expect("clear merchant");
        assert_eq!(cleared.record.merchant_id, None);
        assert_eq!(
            cleared.record.original_description.as_deref(),
            Some("Representative")
        );

        let link = service
            .create_link(
                "spending-record:refund".to_string(),
                "spending-record:purchase".to_string(),
                SpendingRecordLinkType::RefundOf,
                SpendingRecordMetadataSource::Manual,
            )
            .await
            .expect("create refund link");
        assert_eq!(
            service
                .list_links("spending-record:purchase")
                .await
                .expect("list links")
                .len(),
            1
        );
        let mut conn = get_connection(&repository.pool).expect("connection");
        let entities = crate::schema::sync_outbox::table
            .select(crate::schema::sync_outbox::entity)
            .distinct()
            .load::<String>(&mut conn)
            .expect("sync outbox entities");
        assert!(entities.contains(&"spending_merchant".to_string()));
        assert!(entities.contains(&"spending_merchant_alias".to_string()));
        assert!(entities.contains(&"spending_record".to_string()));
        assert!(entities.contains(&"spending_record_link".to_string()));
        service
            .delete_link(&link.id)
            .await
            .expect("delete refund link");
        assert!(service
            .list_links("spending-record:purchase")
            .await
            .expect("list links after delete")
            .is_empty());
    }
}
