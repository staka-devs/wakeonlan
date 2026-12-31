use std::{
    env,
    future::Future,
    panic,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result};
use sea_orm::DatabaseConnection;
use sqlx::{AssertSqlSafe, Executor, PgPool};

use crate::{
    application::ports::{
        history_repository::HistoryRepository, machine_repository::MachineRepository,
    },
    domain::machine::{CheckHost, MacAddress, MachineUpdate, NewMachine, NullableUpdate},
    infrastructure::db::{
        connect, pg_history_repository::PgHistoryRepository,
        pg_machine_repository::PgMachineRepository, run_migrations,
    },
};

struct TestDatabase {
    admin_url: String,
    db_name: String,
    db: DatabaseConnection,
}

impl TestDatabase {
    async fn create() -> Result<Self> {
        let base_url = env::var("TEST_DATABASE_URL")
            .or_else(|_| env::var("DATABASE_URL"))
            .unwrap_or_else(|_| {
                "postgres://wakeonlan:wakeonlan@127.0.0.1:5433/wakeonlan".to_string()
            });
        let admin_url = replace_db_name(&base_url, "postgres");
        let db_name = format!(
            "wakeonlan_test_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );

        let admin_pool = PgPool::connect(&admin_url)
            .await
            .with_context(|| format!("failed to connect admin database: {admin_url}"))?;
        admin_pool
            .execute(AssertSqlSafe(create_database_sql(&db_name)))
            .await
            .with_context(|| format!("failed to create temporary database: {db_name}"))?;

        let database_url = replace_db_name(&base_url, &db_name);
        let db = match connect(&database_url).await {
            Ok(db) => db,
            Err(err) => {
                drop_database(&admin_url, &db_name).await;
                return Err(err)
                    .with_context(|| format!("failed to connect temporary database: {db_name}"));
            }
        };

        if let Err(err) = run_migrations(&db).await {
            drop(db);
            drop_database(&admin_url, &db_name).await;
            return Err(err).with_context(|| {
                format!("failed to run migrations for temporary database: {db_name}")
            });
        }

        Ok(Self {
            admin_url,
            db_name,
            db,
        })
    }

    async fn cleanup(self) {
        drop(self.db);

        drop_database(&self.admin_url, &self.db_name).await;
    }
}

async fn drop_database(admin_url: &str, db_name: &str) {
    let admin_pool = match PgPool::connect(admin_url).await {
        Ok(p) => p,
        Err(e) => {
            eprintln!("drop_database: admin connect failed: {e}");
            return;
        }
    };

    if let Err(e) = admin_pool
        .execute(AssertSqlSafe(drop_database_sql(db_name)))
        .await
    {
        eprintln!("drop_database: failed to drop {db_name}: {e}");
    }
}

fn create_database_sql(db_name: &str) -> String {
    format!(r#"CREATE DATABASE "{}""#, db_name)
}

fn drop_database_sql(db_name: &str) -> String {
    format!(r#"DROP DATABASE IF EXISTS "{}" WITH (FORCE)"#, db_name)
}

async fn with_test_database<F, Fut>(test_fn: F)
where
    F: FnOnce(DatabaseConnection) -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    let test_db = TestDatabase::create().await.unwrap();
    let db = test_db.db.clone();
    let result = tokio::spawn(test_fn(db)).await;

    test_db.cleanup().await;

    match result {
        Ok(()) => {}
        Err(err) if err.is_panic() => panic::resume_unwind(err.into_panic()),
        Err(err) => panic!("integration test task failed: {err}"),
    }
}

fn replace_db_name(url: &str, db_name: &str) -> String {
    let (base, query) = match url.split_once('?') {
        Some((base, query)) => (base, Some(query)),
        None => (url, None),
    };
    let slash = base
        .rfind('/')
        .expect("database url must contain database name");
    let replaced = format!("{}/{}", &base[..slash], db_name);
    match query {
        Some(query) => format!("{}?{}", replaced, query),
        None => replaced,
    }
}

fn sample_new_machine(name: &str, check_host: Option<&str>) -> NewMachine {
    NewMachine {
        name: name.to_string(),
        mac_address: MacAddress::new("AA:BB:CC:DD:EE:FF").unwrap(),
        broadcast_address: "255.255.255.255".to_string(),
        wol_port: 9,
        check_host: check_host.map(|host| CheckHost::new(host).unwrap()),
        description: Some(format!("{} description", name)),
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL on 127.0.0.1:5433 or TEST_DATABASE_URL"]
async fn machine_repository_create_and_find_preserves_check_host() {
    with_test_database(|db| async move {
        let repo = PgMachineRepository::new(db);

        let created = repo
            .create(sample_new_machine("NAS", Some("nas.local")))
            .await
            .unwrap();
        let fetched = repo.find_by_id(created.id).await.unwrap().unwrap();
        let machines = repo.find_all().await.unwrap();

        assert_eq!(created.name, "NAS");
        assert_eq!(created.check_host.as_ref().unwrap().value(), "nas.local");
        assert_eq!(fetched.check_host.as_ref().unwrap().value(), "nas.local");
        assert_eq!(machines.len(), 1);
    })
    .await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL on 127.0.0.1:5433 or TEST_DATABASE_URL"]
async fn machine_repository_update_can_clear_check_host() {
    with_test_database(|db| async move {
        let repo = PgMachineRepository::new(db);
        let created = repo
            .create(sample_new_machine("Desktop", Some("desktop.local")))
            .await
            .unwrap();

        let updated = repo
            .update(
                created.id,
                MachineUpdate {
                    name: Some("Desktop Updated".to_string()),
                    mac_address: None,
                    broadcast_address: None,
                    wol_port: None,
                    check_host: NullableUpdate::Clear,
                    description: NullableUpdate::Set("updated".to_string()),
                },
            )
            .await
            .unwrap()
            .unwrap();
        let fetched = repo.find_by_id(created.id).await.unwrap().unwrap();

        assert_eq!(updated.name, "Desktop Updated");
        assert!(updated.check_host.is_none());
        assert!(fetched.check_host.is_none());
        assert_eq!(fetched.description.as_deref(), Some("updated"));
    })
    .await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL on 127.0.0.1:5433 or TEST_DATABASE_URL"]
async fn history_repository_record_and_query_returns_machine_name() {
    with_test_database(|db| async move {
        let machine_repo = PgMachineRepository::new(db.clone());
        let history_repo = PgHistoryRepository::new(db);
        let machine = machine_repo
            .create(sample_new_machine("Server", Some("server.local")))
            .await
            .unwrap();

        history_repo.record(machine.id, true).await.unwrap();
        history_repo.record(machine.id, false).await.unwrap();

        let machine_rows = history_repo
            .find_by_machine(machine.id, 10, 0)
            .await
            .unwrap();
        let all_rows = history_repo.find_all(10, 0).await.unwrap();

        assert_eq!(machine_rows.len(), 2);
        assert_eq!(all_rows.len(), 2);
        assert!(machine_rows.iter().all(|row| row.machine_name == "Server"));
        assert!(machine_rows.iter().any(|row| row.success));
        assert!(machine_rows.iter().any(|row| !row.success));
    })
    .await;
}
