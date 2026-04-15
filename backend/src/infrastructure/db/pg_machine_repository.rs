use async_trait::async_trait;
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, DatabaseConnection, EntityTrait, ModelTrait,
    QueryOrder, TransactionTrait,
};
use sea_orm::entity::prelude::*;

use crate::{
    application::ports::machine_repository::MachineRepository,
    domain::{
        error::DomainError,
        machine::{CheckHost, MacAddress, Machine, MachineUpdate, NewMachine, NullableUpdate},
    },
    infrastructure::db::entities::{check_hosts, machines},
};

// ─── Repository ──────────────────────────────────────────────────────────────

pub struct PgMachineRepository {
    db: DatabaseConnection,
}

impl PgMachineRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn to_domain_err(e: impl std::fmt::Display) -> DomainError {
    DomainError::Internal(e.to_string())
}

/// SeaORM の Model + オプションの check_hosts::Model からドメインの Machine を構築する
fn to_machine(
    m: machines::Model,
    ch: Option<check_hosts::Model>,
) -> Result<Machine, DomainError> {
    Ok(Machine {
        id: m.id,
        name: m.name,
        mac_address: MacAddress::new(&m.mac_address)?,
        broadcast_address: m.broadcast_address,
        wol_port: m.wol_port as u16,
        check_host: ch.map(|c| CheckHost::new(&c.host)).transpose()?,
        description: m.description,
        created_at: m.created_at.with_timezone(&Utc),
        updated_at: m.updated_at.with_timezone(&Utc),
    })
}

#[async_trait]
impl MachineRepository for PgMachineRepository {
    async fn find_all(&self) -> Result<Vec<Machine>, DomainError> {
        let results = machines::Entity::find()
            .find_also_related(check_hosts::Entity)
            .order_by_asc(machines::Column::Name)
            .all(&self.db)
            .await
            .map_err(to_domain_err)?;

        results
            .into_iter()
            .map(|(m, ch)| to_machine(m, ch))
            .collect()
    }

    async fn find_by_id(&self, id: i32) -> Result<Option<Machine>, DomainError> {
        let result = machines::Entity::find_by_id(id)
            .find_also_related(check_hosts::Entity)
            .one(&self.db)
            .await
            .map_err(to_domain_err)?;

        result.map(|(m, ch)| to_machine(m, ch)).transpose()
    }

    async fn create(&self, m: NewMachine) -> Result<Machine, DomainError> {
        let txn = self.db.begin().await.map_err(to_domain_err)?;

        let machine_am = machines::ActiveModel {
            name: Set(m.name),
            mac_address: Set(m.mac_address.value().to_string()),
            broadcast_address: Set(m.broadcast_address),
            wol_port: Set(m.wol_port as i16),
            description: Set(m.description),
            ..Default::default()
        };
        let machine_model = machine_am
            .insert(&txn)
            .await
            .map_err(to_domain_err)?;

        let check_host_model = if let Some(host) = m.check_host {
            let ch_am = check_hosts::ActiveModel {
                machine_id: Set(machine_model.id),
                host: Set(host.value().to_string()),
                ..Default::default()
            };
            Some(ch_am.insert(&txn).await.map_err(to_domain_err)?)
        } else {
            None
        };

        txn.commit().await.map_err(to_domain_err)?;

        to_machine(machine_model, check_host_model)
    }

    async fn update(&self, id: i32, u: MachineUpdate) -> Result<Option<Machine>, DomainError> {
        let txn = self.db.begin().await.map_err(to_domain_err)?;

        let Some(machine_model) = machines::Entity::find_by_id(id)
            .one(&txn)
            .await
            .map_err(to_domain_err)?
        else {
            return Ok(None);
        };

        let MachineUpdate {
            name,
            mac_address,
            broadcast_address,
            wol_port,
            check_host,
            description,
        } = u;

        // 変更があるフィールドのみ Set する
        let mut am: machines::ActiveModel = machine_model.clone().into();
        if let Some(name) = name {
            am.name = Set(name);
        }
        if let Some(mac) = mac_address {
            am.mac_address = Set(mac.value().to_string());
        }
        if let Some(ba) = broadcast_address {
            am.broadcast_address = Set(ba);
        }
        if let Some(port) = wol_port {
            am.wol_port = Set(port as i16);
        }
        match description {
            NullableUpdate::Set(desc) => am.description = Set(Some(desc)),
            NullableUpdate::Clear => am.description = Set(None),
            NullableUpdate::Unchanged => {}
        }
        let updated_machine = am.update(&txn).await.map_err(to_domain_err)?;

        // check_host の変更処理
        let check_host_model = match check_host {
            NullableUpdate::Set(host) => {
                let existing = updated_machine
                    .find_related(check_hosts::Entity)
                    .one(&txn)
                    .await
                    .map_err(to_domain_err)?;

                if let Some(existing_ch) = existing {
                    let mut ch_am: check_hosts::ActiveModel = existing_ch.into();
                    ch_am.host = Set(host.value().to_string());
                    Some(ch_am.update(&txn).await.map_err(to_domain_err)?)
                } else {
                    let ch_am = check_hosts::ActiveModel {
                        machine_id: Set(id),
                        host: Set(host.value().to_string()),
                        ..Default::default()
                    };
                    Some(ch_am.insert(&txn).await.map_err(to_domain_err)?)
                }
            }
            NullableUpdate::Clear => {
                let existing = updated_machine
                    .find_related(check_hosts::Entity)
                    .one(&txn)
                    .await
                    .map_err(to_domain_err)?;

                if let Some(existing_ch) = existing {
                    existing_ch.delete(&txn).await.map_err(to_domain_err)?;
                }
                None
            }
            NullableUpdate::Unchanged => updated_machine
                .find_related(check_hosts::Entity)
                .one(&txn)
                .await
                .map_err(to_domain_err)?,
        };

        txn.commit().await.map_err(to_domain_err)?;

        Ok(Some(to_machine(updated_machine, check_host_model)?))
    }

    async fn delete(&self, id: i32) -> Result<bool, DomainError> {
        let result = machines::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map_err(to_domain_err)?;

        Ok(result.rows_affected > 0)
    }
}
