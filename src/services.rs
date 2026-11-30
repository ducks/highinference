use crate::domain::{Classification, Model};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Filters {
    pub q: String,
    pub class: String,
    pub breeder: String,
    pub architecture: String,
    pub license: String,
    pub format: String,
    pub max_params: String,
    pub min_context: String,
    pub sort: String,
    pub page: usize,
}
impl Default for Filters {
    fn default() -> Self {
        Self {
            q: String::new(),
            class: String::new(),
            breeder: String::new(),
            architecture: String::new(),
            license: String::new(),
            format: String::new(),
            max_params: String::new(),
            min_context: String::new(),
            sort: "name".into(),
            page: 1,
        }
    }
}
impl Filters {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.page > 0 && self.page <= 10000,
            "page must be between 1 and 10000"
        );
        for s in [
            &self.q,
            &self.class,
            &self.breeder,
            &self.architecture,
            &self.license,
            &self.format,
        ] {
            ensure!(s.len() <= 160, "filter is too long");
        }
        ensure!(
            self.class.is_empty()
                || Classification::all()
                    .iter()
                    .any(|c| c.canonical() == self.class),
            "unknown classification"
        );
        ensure!(
            ["name", "parameters", "downloads", "updated"].contains(&self.sort.as_str()),
            "unknown sort order"
        );
        for s in [&self.max_params, &self.min_context] {
            if !s.is_empty() {
                let v = s.parse::<f64>()?;
                ensure!(
                    v.is_finite() && (0.0..=1e12).contains(&v),
                    "numeric filter out of range"
                );
            }
        }
        Ok(())
    }
    pub fn url(&self, page: usize) -> String {
        let mut s = url::form_urlencoded::Serializer::new(String::new());
        for (k, v) in [
            ("q", &self.q),
            ("class", &self.class),
            ("breeder", &self.breeder),
            ("architecture", &self.architecture),
            ("license", &self.license),
            ("format", &self.format),
            ("max_params", &self.max_params),
            ("min_context", &self.min_context),
            ("sort", &self.sort),
        ] {
            if !v.is_empty() {
                s.append_pair(k, v);
            }
        }
        s.append_pair("page", &page.to_string());
        format!("/strains?{}", s.finish())
    }
}
pub fn filter(mut models: Vec<Model>, f: &Filters) -> Vec<Model> {
    let q = f.q.to_lowercase();
    models.retain(|m| {
        (q.is_empty()
            || format!("{} {}", m.repository, m.description)
                .to_lowercase()
                .contains(&q))
            && (f.class.is_empty()
                || m.classifications
                    .iter()
                    .any(|c| c.classification.canonical() == f.class))
            && (f.breeder.is_empty() || m.breeder == f.breeder)
            && (f.architecture.is_empty() || m.text("architecture") == f.architecture)
            && (f.license.is_empty() || m.text("license") == f.license)
            && (f.format.is_empty() || m.formats.contains(&f.format))
            && (f.max_params.is_empty()
                || m.number("parameters")
                    .is_some_and(|p| p <= f.max_params.parse::<f64>().unwrap_or(0.0) * 1e9))
            && (f.min_context.is_empty()
                || m.number("context_length")
                    .is_some_and(|p| p >= f.min_context.parse::<f64>().unwrap_or(0.0)))
    });
    match f.sort.as_str() {
        "parameters" => models.sort_by(|a, b| {
            a.number("parameters")
                .unwrap_or(f64::MAX)
                .total_cmp(&b.number("parameters").unwrap_or(f64::MAX))
                .then(a.repository.cmp(&b.repository))
        }),
        "downloads" => models.sort_by(|a, b| {
            b.number("downloads")
                .unwrap_or(-1.0)
                .total_cmp(&a.number("downloads").unwrap_or(-1.0))
                .then(a.repository.cmp(&b.repository))
        }),
        "updated" => models.sort_by(|a, b| {
            b.text("repository_modified")
                .cmp(&a.text("repository_modified"))
                .then(a.repository.cmp(&b.repository))
        }),
        _ => models.sort_by_key(|m| m.repository.to_lowercase()),
    }
    models
}
pub fn compact(n: Option<f64>) -> String {
    match n {
        Some(v) if v >= 1e9 => format!("{:.2}B", v / 1e9),
        Some(v) if v >= 1e6 => format!("{:.0}M", v / 1e6),
        Some(v) if v >= 1000. => format!("{:.0}k", v / 1000.),
        Some(v) => format!("{v:.0}"),
        None => "Unknown".into(),
    }
}
#[derive(Clone)]
pub struct Card {
    pub name: String,
    pub breeder: String,
    pub href: String,
    pub specimen: String,
    pub badges: Vec<Badge>,
    pub params: String,
    pub context: String,
    pub description: String,
    pub license: String,
}
#[derive(Clone)]
pub struct Badge {
    pub name: String,
    pub canonical: String,
}
impl From<&Model> for Card {
    fn from(m: &Model) -> Self {
        Self {
            name: m.name.clone(),
            breeder: m.breeder.clone(),
            href: m.href(),
            specimen: format!("/specimens/{}.svg", m.id),
            badges: m
                .classifications
                .iter()
                .map(|c| Badge {
                    name: c.classification.display().into(),
                    canonical: c.classification.canonical().into(),
                })
                .collect(),
            params: compact(m.number("parameters")),
            context: compact(m.number("context_length")),
            description: m.description.clone(),
            license: m.text("license"),
        }
    }
}
