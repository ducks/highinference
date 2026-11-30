use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    ProviderReported,
    DeveloperReported,
    Estimated,
    CommunityObserved,
    Measured,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fact {
    pub value: Value,
    pub kind: EvidenceKind,
    pub source: String,
    pub evidence: String,
    pub verification: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Classification {
    Pretrained,
    Merged,
    Adapted,
    Distilled,
    Quantized,
    OriginalWeights,
    Pruned,
    Redistributed,
    ConsumerSuitable,
}
impl Classification {
    pub fn all() -> Vec<Self> {
        vec![
            Self::Pretrained,
            Self::Merged,
            Self::Adapted,
            Self::Distilled,
            Self::Quantized,
            Self::OriginalWeights,
            Self::Pruned,
            Self::Redistributed,
            Self::ConsumerSuitable,
        ]
    }
    pub fn canonical(&self) -> &'static str {
        match self {
            Self::Pretrained => "pretrained",
            Self::Merged => "merged",
            Self::Adapted => "adapted",
            Self::Distilled => "distilled",
            Self::Quantized => "quantized",
            Self::OriginalWeights => "original_weights",
            Self::Pruned => "pruned",
            Self::Redistributed => "redistributed",
            Self::ConsumerSuitable => "consumer_suitable",
        }
    }
    pub fn display(&self) -> &'static str {
        match self {
            Self::Pretrained => "Landrace",
            Self::Merged => "Hybrid",
            Self::Adapted => "Cultivar",
            Self::Distilled => "Dab",
            Self::Quantized => "CBD",
            Self::OriginalWeights => "Flower",
            Self::Pruned => "Shake",
            Self::Redistributed => "Clone",
            Self::ConsumerSuitable => "Homegrown",
        }
    }
    pub fn explanation(&self) -> &'static str {
        match self {
            Self::Pretrained => "Independently pretrained foundation model",
            Self::Merged => "Weight-merged model or documented merged ancestry",
            Self::Adapted => "Fine-tuned or otherwise adapted model",
            Self::Distilled => "Model trained through knowledge distillation",
            Self::Quantized => "Reduced-precision weight representation",
            Self::OriginalWeights => "Original, uncompressed weight representation",
            Self::Pruned => "Model with weights or structures removed",
            Self::Redistributed => "Unmodified model redistribution",
            Self::ConsumerSuitable => "Consumer-hardware suitability under stated conditions",
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassificationClaim {
    pub classification: Classification,
    pub provenance: Fact,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationKind {
    PretrainedFrom,
    FineTunedFrom,
    MergedFrom,
    DistilledFrom,
    QuantizedFrom,
    PrunedFrom,
    RedistributedFrom,
    BaseModelUnspecified,
}
impl RelationKind {
    pub fn canonical(&self) -> &'static str {
        match self {
            Self::PretrainedFrom => "pretrained_from",
            Self::FineTunedFrom => "fine_tuned_from",
            Self::MergedFrom => "merged_from",
            Self::DistilledFrom => "distilled_from",
            Self::QuantizedFrom => "quantized_from",
            Self::PrunedFrom => "pruned_from",
            Self::RedistributedFrom => "redistributed_from",
            Self::BaseModelUnspecified => "base_model_unspecified",
        }
    }
    pub fn display(&self) -> &'static str {
        match self {
            Self::PretrainedFrom => "Pretrained from",
            Self::FineTunedFrom => "Fine-tuned from",
            Self::MergedFrom => "Merged from",
            Self::DistilledFrom => "Knowledge distilled from",
            Self::QuantizedFrom => "Quantized from",
            Self::PrunedFrom => "Pruned from",
            Self::RedistributedFrom => "Redistributed from",
            Self::BaseModelUnspecified => "Declared base · relationship unspecified",
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub parent_repository: String,
    pub kind: RelationKind,
    pub provenance: Fact,
    pub confidence: String,
    pub discovered_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub repository: String,
    pub name: String,
    pub breeder: String,
    pub revision: String,
    pub description: String,
    pub editorial_note: String,
    pub classifications: Vec<ClassificationClaim>,
    pub facts: BTreeMap<String, Fact>,
    pub relationships: Vec<Relationship>,
    pub formats: Vec<String>,
    pub datasets: Vec<String>,
    pub fetched_at: String,
    pub source_url: String,
}
impl Model {
    pub fn number(&self, key: &str) -> Option<f64> {
        self.facts.get(key)?.value.as_f64()
    }
    pub fn text(&self, key: &str) -> String {
        self.facts
            .get(key)
            .map(|f| match &f.value {
                Value::String(s) => s.clone(),
                v => v.to_string(),
            })
            .unwrap_or_else(|| "Unknown".into())
    }
    pub fn has(&self, c: Classification) -> bool {
        self.classifications.iter().any(|x| x.classification == c)
    }
    pub fn href(&self) -> String {
        format!("/strains/{}", self.repository)
    }
}
pub fn stable_id(repo: &str) -> String {
    format!("{:x}", Sha256::digest(repo.as_bytes()))
}
pub fn valid_repository(id: &str) -> bool {
    let parts: Vec<_> = id.split('/').collect();
    parts.len() == 2
        && parts.iter().all(|p| {
            !p.is_empty()
                && p.len() <= 120
                && *p != "."
                && *p != ".."
                && p.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
        })
}
pub fn valid_source(source: &str) -> bool {
    url::Url::parse(source).is_ok_and(|u| {
        u.scheme() == "https"
            && u.host_str().is_some()
            && u.username().is_empty()
            && u.password().is_none()
    })
}
