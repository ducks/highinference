//! Bounded, metadata-only discovery. Results are proposals, never registry writes.
use crate::{domain::valid_repository, ingestion};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub endpoint: String,
    pub query: BTreeMap<String, String>,
    pub max_candidates: usize,
}

impl Config {
    pub fn url(&self) -> Result<url::Url> {
        ensure!(
            (1..=100).contains(&self.max_candidates),
            "max_candidates must be 1..=100"
        );
        let limit: usize = self
            .query
            .get("limit")
            .context("query.limit is required")?
            .parse()?;
        ensure!((1..=100).contains(&limit), "query.limit must be 1..=100");
        let mut url = url::Url::parse(&self.endpoint)?;
        ensure!(
            matches!(url.scheme(), "http" | "https")
                && url.host_str().is_some()
                && url.username().is_empty()
                && url.password().is_none()
                && url.query().is_none()
                && url.fragment().is_none(),
            "endpoint must be an HTTP(S) URL without credentials, query or fragment"
        );
        url.query_pairs_mut().extend_pairs(&self.query);
        Ok(url)
    }
}

pub fn candidates(response: &Value, known: &[String], max: usize) -> Result<Vec<String>> {
    let entries = response.as_array().context("expected a model-list array")?;
    ensure!(
        entries.len() <= 100,
        "upstream exceeded discovery scan limit"
    );
    let mut seen: HashSet<String> = known.iter().map(|id| id.to_ascii_lowercase()).collect();
    let mut result = Vec::new();
    for entry in entries {
        let id = entry["id"]
            .as_str()
            .context("model-list entry missing ID")?;
        ensure!(
            valid_repository(id),
            "invalid repository ID in discovery response"
        );
        if entry["private"] == true || entry["disabled"] == true {
            continue;
        }
        if seen.insert(id.to_ascii_lowercase()) && result.len() < max {
            result.push(id.to_owned());
        }
    }
    Ok(result)
}

pub async fn discover(config: &Config, known: &[String]) -> Result<String> {
    let url = config.url()?;
    let response = ingestion::HuggingFace::new()?
        .get(url.as_str(), None)
        .await?;
    let body = ingestion::bounded_json(response).await?;
    let ids = candidates(&body, known, config.max_candidates)?;
    let mut report = format!(
        "# High Inference discovery candidates — review before importing\n# Retrieved: {}\n# Source: {}\n# Scanned: {}; candidates: {}\n# One bounded page; not an exhaustive search. Creation date is not release date.\n# Inclusion does not verify open weights, license, classification or lineage.\n",
        chrono::Utc::now().to_rfc3339(),
        url,
        body.as_array().unwrap().len(),
        ids.len()
    );
    for id in ids {
        report.push_str(&id);
        report.push('\n');
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn excludes_known_duplicates_and_unavailable_models_preserving_order() {
        let response = json!([
            {"id":"org/known"}, {"id":"org/new"}, {"id":"ORG/NEW"},
            {"id":"org/private", "private":true},
            {"id":"org/disabled", "disabled":true}, {"id":"org/other"}
        ]);
        assert_eq!(
            candidates(&response, &["ORG/known".into()], 50).unwrap(),
            ["org/new", "org/other"]
        );
        assert_eq!(candidates(&response, &[], 1).unwrap(), ["org/known"]);
        assert!(candidates(&json!({"error":"failure"}), &[], 50).is_err());
        assert!(candidates(&json!([{"id":"../bad"}]), &[], 50).is_err());
        assert!(candidates(&json!([{}]), &[], 50).is_err());
    }

    #[test]
    fn validates_bounded_configuration_and_encodes_queries() {
        let mut config: Config =
            serde_json::from_str(include_str!("../data/discovery.json")).unwrap();
        config.query.insert("search".into(), "a&b".into());
        assert!(config.url().unwrap().as_str().contains("search=a%26b"));
        config.query.insert("limit".into(), "101".into());
        assert!(config.url().is_err());
        config.query.insert("limit".into(), "10".into());
        config.endpoint = "file:///tmp/models".into();
        assert!(config.url().is_err());
    }

    #[tokio::test]
    async fn fetches_a_report_without_importing_or_following_pagination() {
        use axum::{Json, Router, routing::get};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let app = Router::new().route(
            "/api/models",
            get(|| async { Json(json!([{"id":"org/known"}, {"id":"org/candidate"}])) }),
        );
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let mut config: Config =
            serde_json::from_str(include_str!("../data/discovery.json")).unwrap();
        config.endpoint = format!("http://{addr}/api/models");
        let report = discover(&config, &["org/known".into()]).await.unwrap();
        assert!(report.contains("Scanned: 2; candidates: 1"));
        assert!(report.ends_with("org/candidate\n"));
        assert!(!report.contains("org/known"));
        server.abort();
    }
}
