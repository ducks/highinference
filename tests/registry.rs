use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use highinference::{
    domain::*,
    ingestion::{self, Provider, Snapshot},
    services::{self, Filters},
    storage, web,
};
use http_body_util::BodyExt;
use serde_json::json;
use sqlx::SqlitePool;
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
use tower::ServiceExt;

async fn db() -> (tempfile::TempDir, SqlitePool) {
    let d = tempfile::tempdir().unwrap();
    let p = storage::connect(&format!(
        "sqlite://{}",
        d.path().join("test.sqlite").display()
    ))
    .await
    .unwrap();
    (d, p)
}
fn snapshot(name: &str) -> Snapshot {
    serde_json::from_str(&std::fs::read_to_string(format!("data/snapshots/{name}.json")).unwrap())
        .unwrap()
}
#[test]
fn missing_parent_does_not_imply_pretrained() {
    let s = snapshot("deepseek-ai--DeepSeek-R1-Distill-Qwen-1.5B");
    let m = ingestion::normalize(&s, None).unwrap();
    assert!(m.classifications.is_empty());
    assert!(m.relationships.is_empty());
    assert!(!m.facts.contains_key("release_date"));
    assert!(m.facts.contains_key("repository_created"));
}
#[test]
fn untyped_base_is_not_invented_finetune() {
    let s = snapshot("Qwen--Qwen2.5-1.5B-Instruct");
    let m = ingestion::normalize(&s, None).unwrap();
    assert_eq!(m.relationships[0].kind, RelationKind::BaseModelUnspecified);
    assert!(m.classifications.is_empty());
}
#[test]
fn student_weights_and_teacher_are_different_edges() {
    let s = snapshot("deepseek-ai--DeepSeek-R1-Distill-Qwen-1.5B");
    let c = ingestion::curation(Path::new("data/curation.json")).unwrap();
    let m = ingestion::normalize(&s, c.get("deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B")).unwrap();
    assert!(m.has(Classification::Distilled));
    assert!(m.has(Classification::Adapted));
    assert!(!m.has(Classification::Merged));
    assert!(
        m.relationships
            .iter()
            .any(|e| e.parent_repository == "Qwen/Qwen2.5-Math-1.5B"
                && e.kind == RelationKind::FineTunedFrom)
    );
    assert!(
        m.relationships
            .iter()
            .any(|e| e.parent_repository == "deepseek-ai/DeepSeek-R1"
                && e.kind == RelationKind::DistilledFrom)
    );
}
#[test]
fn compound_classification_and_gguf_unknowns() {
    let c = ingestion::curation(Path::new("data/curation.json")).unwrap();
    let s = snapshot("bartowski--DeepSeek-R1-Distill-Qwen-1.5B-GGUF");
    let m =
        ingestion::normalize(&s, c.get("bartowski/DeepSeek-R1-Distill-Qwen-1.5B-GGUF")).unwrap();
    assert!(m.has(Classification::Quantized) && m.has(Classification::Distilled));
    assert!(!m.facts.contains_key("memory"));
    assert!(!m.facts.contains_key("dtype"));
    assert_eq!(m.number("parameters"), Some(1777088000.));
}
#[tokio::test]
async fn reimport_is_idempotent_and_preserves_manual_facts() {
    let (_d, p) = db().await;
    let s = snapshot("Qwen--Qwen2.5-1.5B");
    let m = ingestion::normalize(&s, None).unwrap();
    storage::upsert(&p, &m, &s).await.unwrap();
    let fact = Fact {
        value: json!(4096),
        kind: EvidenceKind::DeveloperReported,
        source: "https://example.org/evidence".into(),
        evidence: "Test correction".into(),
        verification: "manually_verified".into(),
    };
    storage::override_fact(&p, &m.repository, "context_length", &fact)
        .await
        .unwrap();
    storage::upsert(&p, &m, &s).await.unwrap();
    let rows = storage::all(&p).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].number("context_length"), Some(4096.));
    assert_eq!(
        storage::snapshot(&p, &m.repository)
            .await
            .unwrap()
            .unwrap()
            .config
            .unwrap()["max_position_embeddings"],
        json!(131072)
    );
}
struct FakeProvider {
    count: AtomicUsize,
    fail: bool,
}
#[async_trait::async_trait]
impl Provider for FakeProvider {
    async fn fetch(
        &self,
        _id: &str,
        _previous: Option<&Snapshot>,
    ) -> anyhow::Result<Option<Snapshot>> {
        self.count.fetch_add(1, Ordering::SeqCst);
        if self.fail {
            anyhow::bail!("temporary failure")
        }
        Ok(Some(snapshot("Qwen--Qwen2.5-1.5B")))
    }
}
#[tokio::test]
async fn sync_resumes_and_keeps_good_records_on_failure() {
    let (_d, p) = db().await;
    let ids = vec!["Qwen/Qwen2.5-1.5B".into()];
    let c = Default::default();
    let provider = FakeProvider {
        count: AtomicUsize::new(0),
        fail: false,
    };
    ingestion::sync(&p, &provider, &ids, &c, false)
        .await
        .unwrap();
    ingestion::sync(&p, &provider, &ids, &c, false)
        .await
        .unwrap();
    assert_eq!(provider.count.load(Ordering::SeqCst), 1);
    let bad = FakeProvider {
        count: AtomicUsize::new(0),
        fail: true,
    };
    assert!(ingestion::sync(&p, &bad, &ids, &c, true).await.is_err());
    assert_eq!(storage::all(&p).await.unwrap().len(), 1);
    ingestion::sync(&p, &provider, &ids, &c, false)
        .await
        .unwrap();
    assert_eq!(provider.count.load(Ordering::SeqCst), 2);
}
#[test]
fn filter_validation_and_query_encoding() {
    assert!(!valid_repository("../../etc/passwd"));
    assert!(!valid_repository("owner/model?token=x"));
    assert!(
        Filters {
            max_params: "NaN".into(),
            ..Default::default()
        }
        .validate()
        .is_err()
    );
    assert!(
        Filters {
            page: 0,
            ..Default::default()
        }
        .validate()
        .is_err()
    );
    let f = Filters {
        q: "x&breeder=other".into(),
        ..Default::default()
    };
    assert!(f.url(2).contains("q=x%26breeder%3Dother"));
    let m = ingestion::normalize(&snapshot("Qwen--Qwen2.5-1.5B"), None).unwrap();
    assert!(
        services::filter(
            vec![m],
            &Filters {
                max_params: "1".into(),
                ..Default::default()
            }
        )
        .is_empty()
    );
}
async fn request(app: axum::Router, path: &str, hx: bool) -> (StatusCode, String) {
    let mut b = Request::builder().uri(path);
    if hx {
        b = b.header("HX-Request", "true");
    }
    let r = app.oneshot(b.body(Body::empty()).unwrap()).await.unwrap();
    let status = r.status();
    let body =
        String::from_utf8(r.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
    (status, body)
}
#[tokio::test]
async fn routes_filters_htmx_profile_api_and_escaping() {
    let (_d, p) = db().await;
    let c = ingestion::curation(Path::new("data/curation.json")).unwrap();
    assert_eq!(
        ingestion::import(&p, Path::new("data/snapshots"), &c)
            .await
            .unwrap(),
        ingestion::ids(Path::new("data/curated.txt")).unwrap().len()
    );
    let app = web::router(web::App {
        pool: p,
        base_url: Arc::new("https://highinference.dev".into()),
    });
    for path in [
        "/",
        "/strains",
        "/field-guide",
        "/breeders",
        "/healthz",
        "/readyz",
        "/sitemap.xml",
        "/api/v1/taxonomy",
        "/api/v1/breeders",
    ] {
        assert_eq!(
            request(app.clone(), path, false).await.0,
            StatusCode::OK,
            "{path}"
        );
    }
    let (_, page) = request(
        app.clone(),
        "/strains/deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B",
        false,
    )
    .await;
    assert!(
        page.contains("Qwen2.5-Math-1.5B")
            && page.contains("Knowledge distilled from")
            && page.contains("Unknown")
    );
    let (_, partial) = request(app.clone(), "/strains?class=quantized", true).await;
    assert!(partial.contains("GGUF"));
    assert!(!partial.contains("<!doctype"));
    let (_, escaped) = request(
        app.clone(),
        "/strains?q=%3Cscript%3Ealert(1)%3C%2Fscript%3E",
        false,
    )
    .await;
    assert!(!escaped.contains("<script>alert(1)</script>"));
    assert_eq!(
        request(app.clone(), "/strains?page=0", false).await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(app.clone(), "/strains/no/model", false).await.0,
        StatusCode::NOT_FOUND
    );
    let (_, body) = request(app, "/api/v1/models?class=distilled", false).await;
    let data: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(data["total"], 8);
    assert!(
        data["data"][0]["classifications"][0]["classification"]
            .as_str()
            .is_some()
    );
}

#[test]
fn reviewed_llama_pruning_and_distillation_are_not_independent_pretraining() {
    let c = ingestion::curation(Path::new("data/curation.json")).unwrap();
    let s = snapshot("meta-llama--Llama-3.2-1B-Instruct");
    let m = ingestion::normalize(&s, c.get("meta-llama/Llama-3.2-1B-Instruct")).unwrap();
    for expected in [
        Classification::Pruned,
        Classification::Distilled,
        Classification::Adapted,
    ] {
        assert!(
            m.classifications
                .iter()
                .any(|claim| claim.classification == expected)
        );
    }
    assert!(
        !m.classifications
            .iter()
            .any(|claim| claim.classification == Classification::Pretrained)
    );
    assert_eq!(
        m.relationships
            .iter()
            .filter(|r| r.kind == RelationKind::DistilledFrom)
            .count(),
        2
    );
    assert!(
        m.relationships
            .iter()
            .any(|r| r.kind == RelationKind::FineTunedFrom
                && r.parent_repository == "meta-llama/Llama-3.2-1B")
    );
    assert!(
        !m.relationships
            .iter()
            .any(|r| r.kind == RelationKind::PrunedFrom)
    );
}

#[test]
fn mixture_of_experts_is_not_evidence_of_weight_merging() {
    let c = ingestion::curation(Path::new("data/curation.json")).unwrap();
    let s = snapshot("mistralai--Mixtral-8x7B-v0.1");
    let m = ingestion::normalize(&s, c.get("mistralai/Mixtral-8x7B-v0.1")).unwrap();
    assert!(
        m.classifications
            .iter()
            .any(|claim| claim.classification == Classification::Pretrained)
    );
    assert!(
        !m.classifications
            .iter()
            .any(|claim| claim.classification == Classification::Merged)
    );
    assert!(m.relationships.is_empty());
}
