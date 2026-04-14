use async_trait::async_trait;
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait,
    QueryFilter, QueryOrder, QuerySelect,
};

use crate::{
    application::ports::history_repository::HistoryRepository,
    domain::{error::DomainError, wake_history::WakeHistory},
    infrastructure::db::entities::{machines, wake_histories},
};

pub struct PgHistoryRepository {
    db: DatabaseConnection,
}

impl PgHistoryRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn to_domain_err(e: impl std::fmt::Display) -> DomainError {
    DomainError::Internal(e.to_string())
}

fn to_wake_history(wh: wake_histories::Model, machine: machines::Model) -> WakeHistory {
    WakeHistory {
        id: wh.id,
        machine_id: wh.machine_id,
        machine_name: machine.name,
        triggered_at: wh.triggered_at.with_timezone(&Utc),
        success: wh.success,
        note: wh.note,
    }
}

#[async_trait]
impl HistoryRepository for PgHistoryRepository {
    async fn find_all(&self, limit: i64, offset: i64) -> Result<Vec<WakeHistory>, DomainError> {
        let rows = wake_histories::Entity::find()
            .order_by_desc(wake_histories::Column::TriggeredAt)
            .offset(offset as u64)
            .limit(limit as u64)
            .all(&self.db)
            .await
            .map_err(to_domain_err)?;

        // 関連する machines を一括取得（N+1 回避）
        let machine_ids: Vec<i32> = rows.iter().map(|wh| wh.machine_id).collect();
        let machines_list = machines::Entity::find()
            .filter(machines::Column::Id.is_in(machine_ids))
            .all(&self.db)
            .await
            .map_err(to_domain_err)?;
        let machine_map: std::collections::HashMap<i32, machines::Model> =
            machines_list.into_iter().map(|m| (m.id, m)).collect();

        rows.into_iter()
            .map(|wh| {
                let machine = machine_map
                    .get(&wh.machine_id)
                    .ok_or_else(|| DomainError::Internal("orphan history record".into()))?
                    .clone();
                Ok(to_wake_history(wh, machine))
            })
            .collect()
    }

    async fn find_by_machine(
        &self,
        machine_id: i32,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<WakeHistory>, DomainError> {
        let machine = machines::Entity::find_by_id(machine_id)
            .one(&self.db)
            .await
            .map_err(to_domain_err)?
            .ok_or(DomainError::NotFound)?;

        let rows = wake_histories::Entity::find()
            .filter(wake_histories::Column::MachineId.eq(machine_id))
            .order_by_desc(wake_histories::Column::TriggeredAt)
            .offset(offset as u64)
            .limit(limit as u64)
            .all(&self.db)
            .await
            .map_err(to_domain_err)?;

        Ok(rows
            .into_iter()
            .map(|wh| to_wake_history(wh, machine.clone()))
            .collect())
    }

    async fn record(&self, machine_id: i32, success: bool) -> Result<WakeHistory, DomainError> {
        let am = wake_histories::ActiveModel {
            machine_id: Set(machine_id),
            success: Set(success),
            ..Default::default()
        };
        let model = am.insert(&self.db).await.map_err(to_domain_err)?;

        let machine = machines::Entity::find_by_id(machine_id)
            .one(&self.db)
            .await
            .map_err(to_domain_err)?
            .ok_or(DomainError::NotFound)?;

        Ok(to_wake_history(model, machine))
    }
}
