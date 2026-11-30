use crate::domain::{Fact, Model};
use crate::ingestion::Snapshot;
use anyhow::{Context, Result};
use sqlx::{
    Row, SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};
use std::{str::FromStr, time::Duration};

pub async fn connect(url: &str) -> Result<SqlitePool> {
    let options = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(10));
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}
pub async fn upsert(pool: &SqlitePool, model: &Model, snapshot: &Snapshot) -> Result<()> {
    let mut tx = pool.begin().await?;
    sqlx::query("INSERT INTO models(id,repository,document,updated_at) VALUES(?,?,?,?) ON CONFLICT(id) DO UPDATE SET document=excluded.document,updated_at=excluded.updated_at")
        .bind(&model.id).bind(&model.repository).bind(serde_json::to_string(model)?).bind(&snapshot.fetched_at).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO snapshots(repository,document,fetched_at) VALUES(?,?,?) ON CONFLICT(repository) DO UPDATE SET document=excluded.document,fetched_at=excluded.fetched_at")
        .bind(&model.repository).bind(serde_json::to_string(snapshot)?).bind(&snapshot.fetched_at).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM relationships WHERE model_id=?")
        .bind(&model.id)
        .execute(&mut *tx)
        .await?;
    for r in &model.relationships {
        sqlx::query(
            "INSERT INTO relationships(model_id,parent_repository,kind,document) VALUES(?,?,?,?)",
        )
        .bind(&model.id)
        .bind(&r.parent_repository)
        .bind(r.kind.canonical())
        .bind(serde_json::to_string(r)?)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}
pub async fn all(pool: &SqlitePool) -> Result<Vec<Model>> {
    let rows = sqlx::query("SELECT document FROM models ORDER BY repository")
        .fetch_all(pool)
        .await?;
    let mut models: Vec<Model> = rows
        .into_iter()
        .map(|r| serde_json::from_str(r.get::<&str, _>(0)))
        .collect::<Result<_, _>>()?;
    let overrides = sqlx::query("SELECT model_id,field,document FROM fact_overrides")
        .fetch_all(pool)
        .await?;
    for r in overrides {
        if let Some(m) = models.iter_mut().find(|m| m.id == r.get::<&str, _>(0)) {
            m.facts
                .insert(r.get(1), serde_json::from_str(r.get::<&str, _>(2))?);
        }
    }
    Ok(models)
}
pub async fn snapshot(pool: &SqlitePool, repo: &str) -> Result<Option<Snapshot>> {
    sqlx::query_scalar::<_, String>("SELECT document FROM snapshots WHERE repository=?")
        .bind(repo)
        .fetch_optional(pool)
        .await?
        .map(|s| serde_json::from_str(&s).context("invalid stored snapshot"))
        .transpose()
}
pub async fn set_sync(pool: &SqlitePool, repo: &str, error: Option<&str>) -> Result<()> {
    sqlx::query("INSERT INTO sync_state(repository,checked_at,last_error) VALUES(?,?,?) ON CONFLICT(repository) DO UPDATE SET checked_at=excluded.checked_at,last_error=excluded.last_error")
        .bind(repo).bind(chrono::Utc::now().to_rfc3339()).bind(error).execute(pool).await?;
    Ok(())
}
pub async fn fresh(pool: &SqlitePool, repo: &str, hours: i64) -> Result<bool> {
    let row = sqlx::query("SELECT checked_at,last_error FROM sync_state WHERE repository=?")
        .bind(repo)
        .fetch_optional(pool)
        .await?;
    Ok(row.is_some_and(|r| {
        r.get::<Option<String>, _>(1).is_none()
            && chrono::DateTime::parse_from_rfc3339(r.get::<&str, _>(0))
                .is_ok_and(|t| chrono::Utc::now().signed_duration_since(t).num_hours() < hours)
    }))
}
pub async fn override_fact(pool: &SqlitePool, repo: &str, field: &str, fact: &Fact) -> Result<()> {
    anyhow::ensure!(
        crate::domain::valid_source(&fact.source),
        "source must be an HTTPS URL"
    );
    anyhow::ensure!(!fact.evidence.trim().is_empty(), "evidence is required");
    anyhow::ensure!(
        [
            "architecture",
            "parameters",
            "active_parameters",
            "context_length",
            "license",
            "release_date",
            "capabilities",
            "behavior",
            "throughput",
            "memory"
        ]
        .contains(&field),
        "unsupported fact field"
    );
    if ["parameters", "active_parameters", "context_length"].contains(&field) {
        anyhow::ensure!(
            fact.value.as_u64().is_some_and(|x| x > 0),
            "numeric fact must be a positive integer"
        );
    }
    sqlx::query("INSERT INTO fact_overrides(model_id,field,document) VALUES(?,?,?) ON CONFLICT(model_id,field) DO UPDATE SET document=excluded.document")
        .bind(crate::domain::stable_id(repo)).bind(field).bind(serde_json::to_string(fact)?).execute(pool).await?;
    Ok(())
}
