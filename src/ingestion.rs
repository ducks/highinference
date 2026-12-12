use crate::{domain::*, storage};
use anyhow::{Context, Result, bail, ensure};
use async_trait::async_trait;
use chrono::Utc;
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::{collections::BTreeMap, path::Path, time::Duration};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub source_url: String,
    pub fetched_at: String,
    pub etag: Option<String>,
    pub metadata: Value,
    pub config: Option<Value>,
    #[serde(default)]
    pub config_error: Option<String>,
}
#[derive(Debug, Deserialize)]
pub struct Curated {
    pub classes: Vec<Classification>,
    pub description: String,
    pub editorial_note: String,
    pub source: String,
    pub evidence: String,
    pub edges: Vec<CuratedEdge>,
}
#[derive(Debug, Deserialize)]
pub struct CuratedEdge {
    pub parent: String,
    pub kind: RelationKind,
}
pub fn curation(path: &Path) -> Result<BTreeMap<String, Curated>> {
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}
pub fn ids(path: &Path) -> Result<Vec<String>> {
    let ids: Vec<String> = std::fs::read_to_string(path)?
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .map(str::to_owned)
        .collect();
    ensure!(ids.len() <= 100, "at most 100 curated repositories per run");
    ensure!(
        ids.iter().all(|s| valid_repository(s)),
        "invalid repository ID"
    );
    Ok(ids)
}
#[async_trait]
pub trait Provider {
    async fn fetch(&self, id: &str, previous: Option<&Snapshot>) -> Result<Option<Snapshot>>;
}
pub struct HuggingFace {
    client: Client,
}
impl HuggingFace {
    pub fn new() -> Result<Self> {
        Ok(Self {
            client: Client::builder()
                .timeout(Duration::from_secs(45))
                .user_agent("highinference/20261130.0.0 (metadata-only registry)")
                .build()?,
        })
    }
    pub(crate) async fn get(&self, url: &str, etag: Option<&str>) -> Result<reqwest::Response> {
        for attempt in 0..4 {
            let mut request = self.client.get(url);
            if let Some(e) = etag {
                request = request.header("If-None-Match", e);
            }
            let response = request.send().await?;
            if response.status() == StatusCode::TOO_MANY_REQUESTS
                || response.status().is_server_error()
            {
                let delay = response
                    .headers()
                    .get("Retry-After")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| {
                        v.parse::<u64>().ok().or_else(|| {
                            chrono::DateTime::parse_from_rfc2822(v).ok().map(|d| {
                                (d.with_timezone(&Utc) - Utc::now()).num_seconds().max(1) as u64
                            })
                        })
                    })
                    .unwrap_or(2_u64.pow(attempt + 1));
                if attempt == 3 || delay > 60 {
                    bail!(
                        "upstream {}: retry later ({} seconds)",
                        response.status(),
                        delay
                    );
                }
                tokio::time::sleep(Duration::from_secs(delay)).await;
            } else {
                return Ok(response.error_for_status()?);
            }
        }
        unreachable!()
    }
}
pub(crate) async fn bounded_json(mut response: reqwest::Response) -> Result<Value> {
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        ensure!(
            body.len() + chunk.len() <= 8 * 1024 * 1024,
            "metadata response exceeds 8 MiB"
        );
        body.extend_from_slice(&chunk);
    }
    Ok(serde_json::from_slice(&body)?)
}
#[async_trait]
impl Provider for HuggingFace {
    async fn fetch(&self, id: &str, previous: Option<&Snapshot>) -> Result<Option<Snapshot>> {
        ensure!(valid_repository(id), "invalid Hugging Face ID");
        let source_url = format!("https://huggingface.co/api/models/{id}");
        let response = self
            .get(&source_url, previous.and_then(|p| p.etag.as_deref()))
            .await?;
        if response.status() == StatusCode::NOT_MODIFIED {
            ensure!(previous.is_some(), "304 without cache");
            return Ok(None);
        }
        let etag = response
            .headers()
            .get("etag")
            .and_then(|x| x.to_str().ok())
            .map(str::to_owned);
        let metadata = bounded_json(response).await?;
        ensure!(
            metadata["id"].as_str() == Some(id),
            "upstream repository identity mismatch"
        );
        let sha = metadata["sha"]
            .as_str()
            .context("metadata missing revision")?;
        ensure!(
            sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()),
            "invalid revision"
        );
        let config_result = async {
            bounded_json(
                self.get(
                    &format!("https://huggingface.co/{id}/resolve/{sha}/config.json"),
                    None,
                )
                .await?,
            )
            .await
        }
        .await;
        let (config, config_error) = match config_result {
            Ok(v) => (Some(v), None),
            Err(e) => (None, Some(e.to_string())),
        };
        Ok(Some(Snapshot {
            source_url,
            fetched_at: Utc::now().to_rfc3339(),
            etag,
            metadata,
            config,
            config_error,
        }))
    }
}
pub fn strings(v: &Value) -> Vec<String> {
    if let Some(s) = v.as_str() {
        vec![s.into()]
    } else {
        v.as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    }
}
pub fn normalize(s: &Snapshot, c: Option<&Curated>) -> Result<Model> {
    let d = &s.metadata;
    let repo = d["id"].as_str().context("missing model ID")?;
    ensure!(valid_repository(repo), "invalid repository ID");
    let revision = d["sha"].as_str().context("missing revision")?.to_string();
    let (breeder, name) = repo.split_once('/').unwrap();
    let mut m = Model {
        id: stable_id(repo),
        repository: repo.into(),
        name: name.into(),
        breeder: breeder.into(),
        revision,
        description: format!(
            "A model repository published by {breeder}. Detailed methodology has not been reviewed."
        ),
        editorial_note: "Know your genetics. Start with the source card.".into(),
        classifications: vec![],
        facts: BTreeMap::new(),
        relationships: vec![],
        formats: vec![],
        datasets: strings(&d["cardData"]["datasets"]),
        fetched_at: s.fetched_at.clone(),
        source_url: format!("https://huggingface.co/{repo}"),
    };
    let provider = |value: Value, evidence: &str| Fact {
        value,
        kind: EvidenceKind::ProviderReported,
        source: s.source_url.clone(),
        evidence: evidence.into(),
        verification: "unverified".into(),
    };
    for (key, value, why) in [
        (
            "parameters",
            d["safetensors"]["total"].clone(),
            "Hub-indexed safetensors parameter total; not active parameters",
        ),
        (
            "license",
            d["cardData"]["license"].clone(),
            "Model card license metadata; review the actual license before use",
        ),
        (
            "architecture",
            d["config"]["model_type"].clone(),
            "Hub config summary",
        ),
        (
            "downloads",
            d["downloads"].clone(),
            "Hugging Face download counter at capture time; not unique users",
        ),
        (
            "repository_created",
            d["createdAt"].clone(),
            "Repository creation timestamp, not model release date",
        ),
        (
            "repository_modified",
            d["lastModified"].clone(),
            "Repository modification timestamp",
        ),
        (
            "task",
            d["pipeline_tag"].clone(),
            "Declared task, not a measured capability",
        ),
    ] {
        if !value.is_null() {
            m.facts.insert(key.into(), provider(value, why));
        }
    }
    if let Some(config) = &s.config {
        for (key, field) in [
            ("context_length", "max_position_embeddings"),
            ("architecture", "model_type"),
            ("dtype", "torch_dtype"),
        ] {
            if !config[field].is_null() {
                m.facts.insert(
                    key.into(),
                    Fact {
                        value: config[field].clone(),
                        kind: EvidenceKind::DeveloperReported,
                        source: format!(
                            "https://huggingface.co/{repo}/blob/{}/config.json",
                            m.revision
                        ),
                        evidence: format!(
                            "config.json {field}; configured value, not a runtime validation"
                        ),
                        verification: "unverified".into(),
                    },
                );
            }
        }
    } else {
        m.facts.insert(
            "config_status".into(),
            provider(
                json!("Unavailable"),
                s.config_error
                    .as_deref()
                    .unwrap_or("No config.json captured; GGUF repositories often omit it"),
            ),
        );
    }
    for (key, field) in [
        ("parameters", "total"),
        ("architecture", "architecture"),
        ("context_length", "context_length"),
    ] {
        if !m.facts.contains_key(key) && !d["gguf"][field].is_null() {
            m.facts.insert(
                key.into(),
                provider(
                    d["gguf"][field].clone(),
                    "Hub GGUF metadata; repository can contain multiple files/precisions",
                ),
            );
        }
    }
    if let Some(files) = d["siblings"].as_array() {
        for file in files {
            let n = file["rfilename"].as_str().unwrap_or("");
            let f = if n.ends_with(".gguf") {
                Some("GGUF")
            } else if n.ends_with(".safetensors") {
                Some("Safetensors")
            } else {
                None
            };
            if let Some(f) = f
                && !m.formats.iter().any(|x| x == f)
            {
                m.formats.push(f.into());
            }
        }
    }
    let relation = match d["cardData"]["base_model_relation"].as_str() {
        Some("finetune" | "adapter") => RelationKind::FineTunedFrom,
        Some("merge") => RelationKind::MergedFrom,
        Some("quantized") => RelationKind::QuantizedFrom,
        _ => RelationKind::BaseModelUnspecified,
    };
    for parent in strings(&d["cardData"]["base_model"]) {
        if valid_repository(&parent) && parent != repo {
            m.relationships.push(Relationship {
                parent_repository: parent,
                kind: relation,
                provenance: provider(
                    json!(relation.canonical()),
                    "Explicit base_model metadata; an absent relationship type stays unspecified",
                ),
                confidence: "declared".into(),
                discovered_at: s.fetched_at.clone(),
            });
        }
    }
    let class = match relation {
        RelationKind::FineTunedFrom => Some(Classification::Adapted),
        RelationKind::MergedFrom => Some(Classification::Merged),
        RelationKind::QuantizedFrom => Some(Classification::Quantized),
        _ => None,
    };
    if !m.relationships.is_empty()
        && let Some(classification) = class
    {
        m.classifications.push(ClassificationClaim {
            classification,
            provenance: provider(
                json!(classification.canonical()),
                "Explicit base_model_relation metadata",
            ),
        });
    }
    if let Some(c) = c {
        ensure!(valid_source(&c.source), "invalid curation source");
        let fact = |v: Value| Fact {
            value: v,
            kind: EvidenceKind::DeveloperReported,
            source: c.source.clone(),
            evidence: c.evidence.clone(),
            verification: "source_reviewed".into(),
        };
        m.description = c.description.clone();
        m.editorial_note = c.editorial_note.clone();
        m.facts
            .insert("description".into(), fact(json!(c.description)));
        for classification in &c.classes {
            m.classifications
                .retain(|x| x.classification != *classification);
            m.classifications.push(ClassificationClaim {
                classification: *classification,
                provenance: fact(json!(classification.canonical())),
            });
        }
        for edge in &c.edges {
            ensure!(
                valid_repository(&edge.parent) && edge.parent != repo,
                "invalid curated parent"
            );
            m.relationships.retain(|r| {
                r.parent_repository != edge.parent
                    || (r.kind != RelationKind::BaseModelUnspecified && r.kind != edge.kind)
            });
            m.relationships.push(Relationship {
                parent_repository: edge.parent.clone(),
                kind: edge.kind,
                provenance: fact(json!(edge.kind.canonical())),
                confidence: "source_supported".into(),
                discovered_at: s.fetched_at.clone(),
            });
        }
    }
    Ok(m)
}
pub async fn import(
    pool: &SqlitePool,
    directory: &Path,
    curated: &BTreeMap<String, Curated>,
) -> Result<usize> {
    let mut count = 0;
    let mut paths: Vec<_> = std::fs::read_dir(directory)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|s| s == "json"))
        .collect();
    paths.sort();
    for path in paths {
        let snapshot: Snapshot = serde_json::from_slice(&std::fs::read(&path)?)?;
        let id = snapshot.metadata["id"].as_str().context("missing ID")?;
        let m = normalize(&snapshot, curated.get(id))?;
        storage::upsert(pool, &m, &snapshot).await?;
        count += 1;
    }
    Ok(count)
}
pub async fn sync(
    pool: &SqlitePool,
    provider: &dyn Provider,
    repos: &[String],
    curated: &BTreeMap<String, Curated>,
    force: bool,
) -> Result<usize> {
    let mut failures = 0;
    let mut updated = 0;
    for id in repos {
        if !force && storage::fresh(pool, id, 6).await? {
            continue;
        }
        let previous = storage::snapshot(pool, id).await?;
        let result = async {
            let fetched = provider.fetch(id, previous.as_ref()).await?;
            let snapshot = fetched.or(previous).context("304 without prior snapshot")?;
            let model = normalize(&snapshot, curated.get(id))?;
            storage::upsert(pool, &model, &snapshot).await
        }
        .await;
        match result {
            Ok(()) => {
                storage::set_sync(pool, id, None).await?;
                updated += 1;
                tracing::info!(repository = id, "synchronized");
            }
            Err(e) => {
                storage::set_sync(pool, id, Some(&e.to_string())).await?;
                failures += 1;
                tracing::warn!(repository=id,error=%e,"retained prior good record");
            }
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    ensure!(
        failures == 0,
        "{failures} repositories failed; rerun sync to resume"
    );
    Ok(updated)
}
