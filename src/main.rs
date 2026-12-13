use anyhow::{Result, ensure};
use clap::{Parser, Subcommand};
use highinference::{
    discovery,
    domain::{EvidenceKind, Fact},
    ingestion, storage, web,
};
use std::{path::PathBuf, sync::Arc};
#[derive(Parser)]
#[command(version, about = "High Inference — Find your strain.")]
struct Cli {
    #[arg(
        long,
        env = "DATABASE_URL",
        default_value = "sqlite://var/highinference.sqlite",
        global = true
    )]
    database: String,
    #[arg(long, default_value = "data/curation.json", global = true)]
    curation: PathBuf,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Propose new repositories for review without opening the database.
    Discover {
        #[arg(long, default_value = "data/discovery.json")]
        config: PathBuf,
        #[arg(long, default_value = "data/curated.txt")]
        list: PathBuf,
        /// Write a new file; existing files are never overwritten. Default: stdout.
        #[arg(long)]
        output: Option<PathBuf>,
    },
    Serve {
        #[arg(long, env = "BIND", default_value = "127.0.0.1:3000")]
        bind: String,
        #[arg(long, env = "BASE_URL", default_value = "http://127.0.0.1:3000")]
        base_url: String,
    },
    Import {
        #[arg(long, default_value = "data/snapshots")]
        directory: PathBuf,
    },
    Sync {
        #[arg(long, default_value = "data/curated.txt")]
        list: PathBuf,
        #[arg(long)]
        force: bool,
    },
    Validate,
    Override {
        repository: String,
        field: String,
        value: String,
        #[arg(long)]
        source: String,
        #[arg(long)]
        evidence: String,
    },
}
#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "highinference=info,tower_http=info".into()),
        )
        .init();
    let cli = Cli::parse();
    if let Command::Discover {
        config,
        list,
        output,
    } = &cli.command
    {
        let config = serde_json::from_slice(&std::fs::read(config)?)?;
        let report = discovery::discover(&config, &ingestion::ids(list)?).await?;
        if let Some(path) = output {
            use std::io::Write;
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)?;
            file.write_all(report.as_bytes())?;
            eprintln!("Wrote discovery candidates to {}", path.display());
        } else {
            print!("{report}");
        }
        return Ok(());
    }
    if cli.database == "sqlite://var/highinference.sqlite" {
        std::fs::create_dir_all("var")?;
    }
    let pool = storage::connect(&cli.database).await?;
    match cli.command {
        Command::Discover { .. } => unreachable!("handled before opening database"),
        Command::Serve { bind, base_url } => {
            let url = url::Url::parse(&base_url)?;
            ensure!(
                ["http", "https"].contains(&url.scheme())
                    && url.host_str().is_some()
                    && url.path() == "/"
                    && url.query().is_none()
                    && url.fragment().is_none()
                    && url.username().is_empty()
                    && url.password().is_none(),
                "BASE_URL must be an HTTP(S) origin"
            );
            let app = web::router(web::App {
                pool: pool.clone(),
                base_url: Arc::new(base_url.trim_end_matches('/').into()),
            });
            let listener = tokio::net::TcpListener::bind(&bind).await?;
            tracing::info!(%bind,"High Inference ready");
            axum::serve(listener, app)
                .with_graceful_shutdown(shutdown())
                .await?;
        }
        Command::Import { directory } => {
            let c = ingestion::curation(&cli.curation)?;
            let n = ingestion::import(&pool, &directory, &c).await?;
            println!("Imported {n} real metadata snapshots.");
        }
        Command::Sync { list, force } => {
            let c = ingestion::curation(&cli.curation)?;
            let n = ingestion::sync(
                &pool,
                &ingestion::HuggingFace::new()?,
                &ingestion::ids(&list)?,
                &c,
                force,
            )
            .await?;
            println!("Synchronized {n} records.");
        }
        Command::Validate => {
            let models = storage::all(&pool).await?;
            ensure!(
                !models.is_empty(),
                "registry is empty; run import or sync first"
            );
            for m in &models {
                ensure!(
                    m.id == highinference::domain::stable_id(&m.repository),
                    "invalid stable ID"
                );
                for r in &m.relationships {
                    ensure!(
                        highinference::domain::valid_repository(&r.parent_repository)
                            && highinference::domain::valid_source(&r.provenance.source)
                            && !r.provenance.evidence.is_empty(),
                        "invalid relationship evidence"
                    );
                }
            }
            println!(
                "Validated {} models and their relationship evidence.",
                models.len()
            );
        }
        Command::Override {
            repository,
            field,
            value,
            source,
            evidence,
        } => {
            let fact = Fact {
                value: serde_json::from_str(&value).unwrap_or(serde_json::Value::String(value)),
                kind: EvidenceKind::DeveloperReported,
                source,
                evidence,
                verification: "manually_verified".into(),
            };
            storage::override_fact(&pool, &repository, &field, &fact).await?;
            println!("Stored manual override; future imports will preserve it.");
        }
    }
    pool.close().await;
    Ok(())
}
async fn shutdown() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("install Ctrl-C handler");
    };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("install SIGTERM handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {_=ctrl_c=>{},_=terminate=>{}}
}
