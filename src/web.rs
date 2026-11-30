use crate::{
    domain::*,
    services::{self, Card, Filters},
    storage,
};
use askama::Template;
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use serde_json::json;
use sqlx::SqlitePool;
use std::{collections::BTreeSet, sync::Arc};
use tower_http::{services::ServeDir, trace::TraceLayer};

#[derive(Clone)]
pub struct App {
    pub pool: SqlitePool,
    pub base_url: Arc<String>,
}
#[derive(Debug)]
pub struct Error(pub StatusCode, pub String);
impl From<anyhow::Error> for Error {
    fn from(e: anyhow::Error) -> Self {
        tracing::error!(error=%e,"request failed");
        Self(
            StatusCode::INTERNAL_SERVER_ERROR,
            "The field guide is temporarily unavailable.".into(),
        )
    }
}
impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (self.0, Json(json!({"error":self.1}))).into_response()
    }
}
type WebResult = Result<Response, Error>;
fn render(t: impl Template) -> WebResult {
    Ok(Html(t.render().map_err(anyhow::Error::from)?).into_response())
}
#[derive(Template)]
#[template(path = "home.html")]
struct Home {
    title: String,
    canonical: String,
    featured: Vec<Card>,
    recent: Vec<Card>,
    landraces: Vec<Card>,
    count: usize,
    breeders: Vec<(String, usize)>,
    categories: Vec<Category>,
    lineage: Vec<LineageLink>,
}
struct Category {
    name: String,
    canonical: String,
    description: String,
    count: usize,
}
struct LineageLink {
    name: String,
    href: String,
    kind: String,
}
#[derive(Template)]
#[template(path = "directory.html")]
struct Directory {
    title: String,
    canonical: String,
    filters: Filters,
    results: Results,
    breeders: Vec<String>,
    architectures: Vec<String>,
    licenses: Vec<String>,
    categories: Vec<Category>,
}
#[derive(Template)]
#[template(path = "results.html")]
struct Results {
    cards: Vec<Card>,
    total: usize,
    page: usize,
    pages: usize,
    previous: String,
    next: String,
}
struct FactRow {
    label: String,
    value: String,
    kind: String,
    source: String,
    evidence: String,
}
struct EdgeView {
    name: String,
    href: String,
    kind: String,
    source: String,
    evidence: String,
    verification: String,
}
#[derive(Template)]
#[template(path = "profile.html")]
struct Profile {
    title: String,
    canonical: String,
    card: Card,
    model: Model,
    facts: Vec<FactRow>,
    edges: Vec<EdgeView>,
    related: Vec<Card>,
    datasets: String,
    formats: String,
    claims: Vec<FactRow>,
}
#[derive(Template)]
#[template(path = "guide.html")]
struct Guide {
    title: String,
    canonical: String,
    categories: Vec<Category>,
}
#[derive(Template)]
#[template(path = "breeders.html")]
struct Breeders {
    title: String,
    canonical: String,
    breeders: Vec<(String, usize)>,
}
fn categories(models: &[Model]) -> Vec<Category> {
    Classification::all()
        .iter()
        .map(|c| Category {
            name: c.display().into(),
            canonical: c.canonical().into(),
            description: c.explanation().into(),
            count: models.iter().filter(|m| m.has(*c)).count(),
        })
        .collect()
}
fn breeder_counts(models: &[Model]) -> Vec<(String, usize)> {
    let names: BTreeSet<_> = models.iter().map(|m| m.breeder.clone()).collect();
    names
        .into_iter()
        .map(|b| {
            let n = models.iter().filter(|m| m.breeder == b).count();
            (b, n)
        })
        .collect()
}
pub fn router(app: App) -> Router {
    Router::new()
        .route("/", get(home))
        .route("/strains", get(directory))
        .route("/strains/{owner}/{name}", get(profile))
        .route("/field-guide", get(guide))
        .route("/breeders", get(breeders))
        .route("/specimens/{id}", get(specimen))
        .route("/healthz", get(|| async { Json(json!({"status":"ok"})) }))
        .route("/readyz", get(ready))
        .route("/sitemap.xml", get(sitemap))
        .route(
            "/robots.txt",
            get(|| async { "User-agent: *\nAllow: /\nDisallow: /api/\n" }),
        )
        .route("/api/v1/models", get(api_models))
        .route("/api/v1/search", get(api_models))
        .route("/api/v1/models/{id}", get(api_model))
        .route("/api/v1/models/{id}/relationships", get(api_relationships))
        .route("/api/v1/taxonomy", get(api_taxonomy))
        .route("/api/v1/breeders", get(api_breeders))
        .nest_service("/static", ServeDir::new("static"))
        .fallback(|| async {
            Error(
                StatusCode::NOT_FOUND,
                "This specimen is not in the collection.".into(),
            )
        })
        .layer(TraceLayer::new_for_http())
        .with_state(app)
}
async fn home(State(app): State<App>) -> WebResult {
    let all = storage::all(&app.pool).await?;
    let chosen = [
        "deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B",
        "mlabonne/NeuralBeagle14-7B",
        "bartowski/DeepSeek-R1-Distill-Qwen-1.5B-GGUF",
    ];
    let featured = chosen
        .iter()
        .filter_map(|id| all.iter().find(|m| m.repository == *id))
        .map(Card::from)
        .collect();
    let recent = services::filter(
        all.clone(),
        &Filters {
            sort: "updated".into(),
            ..Default::default()
        },
    )
    .iter()
    .take(4)
    .map(Card::from)
    .collect();
    let landraces = services::filter(
        all.clone(),
        &Filters {
            class: "pretrained".into(),
            sort: "downloads".into(),
            ..Default::default()
        },
    )
    .iter()
    .take(3)
    .map(Card::from)
    .collect();
    let lineage = all
        .iter()
        .find(|m| m.repository == chosen[0])
        .map(|m| {
            m.relationships
                .iter()
                .map(|e| LineageLink {
                    name: e.parent_repository.clone(),
                    href: format!("/strains/{}", e.parent_repository),
                    kind: e.kind.display().into(),
                })
                .collect()
        })
        .unwrap_or_default();
    render(Home {
        title: "High Inference — Find your strain.".into(),
        canonical: format!("{}/", app.base_url),
        featured,
        recent,
        landraces,
        count: all.len(),
        breeders: breeder_counts(&all),
        categories: categories(&all),
        lineage,
    })
}
fn results(all: Vec<Model>, f: &Filters) -> Results {
    let filtered = services::filter(all, f);
    let total = filtered.len();
    let pages = total.div_ceil(9).max(1);
    Results {
        cards: filtered
            .iter()
            .skip((f.page - 1) * 9)
            .take(9)
            .map(Card::from)
            .collect(),
        total,
        page: f.page,
        pages,
        previous: if f.page > 1 {
            f.url(f.page - 1)
        } else {
            String::new()
        },
        next: if f.page < pages {
            f.url(f.page + 1)
        } else {
            String::new()
        },
    }
}
async fn directory(
    State(app): State<App>,
    Query(filters): Query<Filters>,
    headers: HeaderMap,
) -> WebResult {
    filters
        .validate()
        .map_err(|e| Error(StatusCode::BAD_REQUEST, e.to_string()))?;
    let all = storage::all(&app.pool).await?;
    let results = results(all.clone(), &filters);
    if headers.get("HX-Request").is_some_and(|x| x == "true")
        && !headers.contains_key("HX-History-Restore-Request")
    {
        let mut response = render(results)?;
        response.headers_mut().insert(
            header::VARY,
            "HX-Request, HX-History-Restore-Request".parse().unwrap(),
        );
        return Ok(response);
    }
    let distinct = |key: &str| {
        all.iter()
            .map(|m| m.text(key))
            .filter(|s| s != "Unknown")
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    };
    let mut response = render(Directory {
        title: "Strain directory · High Inference".into(),
        canonical: format!("{}/strains", app.base_url),
        breeders: breeder_counts(&all).into_iter().map(|x| x.0).collect(),
        architectures: distinct("architecture"),
        licenses: distinct("license"),
        categories: categories(&all),
        filters,
        results,
    })?;
    response.headers_mut().insert(
        header::VARY,
        "HX-Request, HX-History-Restore-Request".parse().unwrap(),
    );
    Ok(response)
}
async fn profile(State(app): State<App>, Path((owner, name)): Path<(String, String)>) -> WebResult {
    let repo = format!("{owner}/{name}");
    let all = storage::all(&app.pool).await?;
    let m = all
        .iter()
        .find(|m| m.repository == repo)
        .cloned()
        .ok_or_else(|| Error(StatusCode::NOT_FOUND, "Model not found".into()))?;
    let facts = [
        ("architecture", "Architecture"),
        ("parameters", "Indexed parameters"),
        ("active_parameters", "Active parameters"),
        ("context_length", "Configured context · tokens"),
        ("dtype", "Declared weight dtype"),
        ("license", "License"),
        ("release_date", "Harvest · release date"),
        ("repository_created", "Repository created"),
        ("task", "Declared task"),
        ("capabilities", "Measured capabilities"),
        ("behavior", "Behavioral characteristics"),
        ("throughput", "Yield · throughput"),
        ("memory", "Grow space · runtime memory"),
    ]
    .iter()
    .map(|(k, label)| {
        let f = m.facts.get(*k);
        FactRow {
            label: label.to_string(),
            value: m.text(k),
            kind: f
                .map(|f| format!("{:?}", f.kind))
                .unwrap_or_else(|| "Not recorded".into()),
            source: f.map(|f| f.source.clone()).unwrap_or_default(),
            evidence: f
                .map(|f| f.evidence.clone())
                .unwrap_or_else(|| "No supported value in this collection.".into()),
        }
    })
    .collect();
    let edges = m
        .relationships
        .iter()
        .map(|e| EdgeView {
            name: e.parent_repository.clone(),
            href: all
                .iter()
                .find(|m| m.repository == e.parent_repository)
                .map(Model::href)
                .unwrap_or_else(|| format!("https://huggingface.co/{}", e.parent_repository)),
            kind: e.kind.display().into(),
            source: e.provenance.source.clone(),
            evidence: e.provenance.evidence.clone(),
            verification: e.provenance.verification.clone(),
        })
        .collect();
    let related = all
        .iter()
        .filter(|o| {
            o.id != m.id
                && (o.breeder == m.breeder
                    || o.relationships
                        .iter()
                        .any(|r| r.parent_repository == m.repository))
        })
        .take(3)
        .map(Card::from)
        .collect();
    let claims = m
        .classifications
        .iter()
        .map(|c| FactRow {
            label: c.classification.display().into(),
            value: c.classification.canonical().into(),
            kind: c.provenance.verification.clone(),
            source: c.provenance.source.clone(),
            evidence: c.provenance.evidence.clone(),
        })
        .collect();
    render(Profile {
        title: format!("{} · High Inference", m.name),
        canonical: format!("{}{}", app.base_url, m.href()),
        card: Card::from(&m),
        facts,
        edges,
        related,
        datasets: if m.datasets.is_empty() {
            "Unknown / not declared in structured metadata".into()
        } else {
            m.datasets.join(", ")
        },
        formats: if m.formats.is_empty() {
            "Unknown".into()
        } else {
            m.formats.join(", ")
        },
        claims,
        model: m,
    })
}
async fn guide(State(app): State<App>) -> WebResult {
    let all = storage::all(&app.pool).await?;
    render(Guide {
        title: "The field guide · High Inference".into(),
        canonical: format!("{}/field-guide", app.base_url),
        categories: categories(&all),
    })
}
async fn breeders(State(app): State<App>) -> WebResult {
    render(Breeders {
        title: "Breeders · High Inference".into(),
        canonical: format!("{}/breeders", app.base_url),
        breeders: breeder_counts(&storage::all(&app.pool).await?),
    })
}
async fn ready(State(app): State<App>) -> WebResult {
    sqlx::query("SELECT 1 FROM models LIMIT 1")
        .fetch_optional(&app.pool)
        .await
        .map_err(anyhow::Error::from)?;
    Ok(Json(json!({"status":"ready"})).into_response())
}
async fn api_models(State(app): State<App>, Query(f): Query<Filters>) -> WebResult {
    f.validate()
        .map_err(|e| Error(StatusCode::BAD_REQUEST, e.to_string()))?;
    let rows = services::filter(storage::all(&app.pool).await?, &f);
    Ok(Json(json!({"version":"v1","total":rows.len(),"page":f.page,"page_size":9,"data":rows.iter().skip((f.page-1)*9).take(9).collect::<Vec<_>>()})).into_response())
}
async fn lookup(app: &App, id: &str) -> Result<Model, Error> {
    storage::all(&app.pool)
        .await?
        .into_iter()
        .find(|m| m.id == id)
        .ok_or_else(|| Error(StatusCode::NOT_FOUND, "Model not found".into()))
}
async fn api_model(State(app): State<App>, Path(id): Path<String>) -> WebResult {
    Ok(Json(lookup(&app, &id).await?).into_response())
}
async fn api_relationships(State(app): State<App>, Path(id): Path<String>) -> WebResult {
    Ok(Json(lookup(&app, &id).await?.relationships).into_response())
}
async fn api_taxonomy() -> Response {
    Json(Classification::all().iter().map(|c|json!({"id":c.canonical(),"presentation":{"name":c.display()},"description":c.explanation()})).collect::<Vec<_>>()).into_response()
}
async fn api_breeders(State(app): State<App>) -> WebResult {
    Ok(Json(breeder_counts(&storage::all(&app.pool).await?).iter().map(|(id,count)|json!({"id":id,"model_count":count,"identity":"repository_namespace","description":null})).collect::<Vec<_>>()).into_response())
}
async fn sitemap(State(app): State<App>) -> WebResult {
    let all = storage::all(&app.pool).await?;
    let mut paths = vec![
        "/".into(),
        "/strains".into(),
        "/field-guide".into(),
        "/breeders".into(),
    ];
    paths.extend(all.iter().map(Model::href));
    let entries = paths
        .iter()
        .map(|p| format!("<url><loc>{}{p}</loc></url>", app.base_url))
        .collect::<String>();
    Ok(([(header::CONTENT_TYPE,"application/xml")],format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{entries}</urlset>")).into_response())
}
async fn specimen(Path(id): Path<String>) -> Response {
    let hash = stable_id(&id);
    let seed = u32::from_str_radix(&hash[..6], 16).unwrap_or(1);
    let mut leaves = String::new();
    for i in 0..7 {
        let angle = (i as f64 - 3.0) * 24.;
        let len = 150. - (i as f64 - 3.).abs() * 18. + (seed % 17) as f64;
        let mut points = String::from("0,0 ");
        for side in [1., -1.] {
            for step in 0..=20 {
                let t = if side > 0. {
                    step as f64 / 20.
                } else {
                    1. - step as f64 / 20.
                };
                let width =
                    (t * std::f64::consts::PI).sin() * 21. * if step % 2 == 0 { 1. } else { 0.72 };
                points.push_str(&format!("{:.1},{:.1} ", side * width, -t * len));
            }
        }
        leaves.push_str(&format!("<g transform=\"rotate({angle})\"><polygon points=\"{points}\" fill=\"#6e8455\" fill-opacity=\".78\" stroke=\"#314d32\" stroke-width=\"1.1\"/><path d=\"M0 0V-{len}\" stroke=\"#d7dab1\" fill=\"none\"/>") );
        for j in 1..6 {
            let t = j as f64 / 7.;
            let w = (t * std::f64::consts::PI).sin() * 18.;
            let y = -t * len;
            leaves.push_str(&format!("<path d=\"M0 {}L{} {}M0 {}L{} {}\" fill=\"none\" stroke=\"#d7dab1\" stroke-width=\".65\" opacity=\".7\"/>",y+12.,w,y,y+12.,-w,y));
        }
        leaves.push_str("</g>");
    }
    ([(header::CONTENT_TYPE,"image/svg+xml"),(header::CACHE_CONTROL,"public, max-age=86400")],format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 330"><circle cx="200" cy="162" r="135" fill="none" stroke="#819171" stroke-opacity=".2"/><circle cx="200" cy="162" r="115" fill="none" stroke="#819171" stroke-opacity=".12"/><path d="M200 255Q205 278 188 300" stroke="#314d32" stroke-width="3" fill="none"/><g transform="translate(200 255)">{leaves}</g><path d="M45 162H65M335 162H355M200 17V37M200 287V307" stroke="#819171" stroke-width="1"/></svg>"##)).into_response()
}
