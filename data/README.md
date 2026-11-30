# Captured metadata

These are real Hugging Face API responses and revision-pinned config.json files,
captured on 2026-11-30. Each JSON snapshot includes its source URL, fetched time,
ETag (if available), raw metadata and optional config. `metadata.sha` identifies
the revision used for config retrieval. No model weights are included.

API facts may include developer-provided evaluation metadata. Phase 1 preserves
that raw material without promoting it into independently measured benchmarks.
Repository creation is not model release. Names are identifiers, not lineage proof.

`curation.json` contains short editorial descriptions and separately reviewed
model-card claims, linked to the exact revision inspected. Descriptions are our
summaries, not verbatim model-card copies. Source-reviewed means the source says
it, not that we reproduced the training or evaluation.

Source data and model licenses remain governed by upstream terms; the software's
MIT license does not relicense model weights or upstream content. In particular,
Beagle14's noncommercial license is visible in the registry.

Future sync writes observations to SQLite; it does not change these fixtures.
To update the fixture set, deliberately capture and review new source snapshots.

## Expanded collection

The collection now includes 48 repositories across 15 publisher namespaces.
The additional 32 cover Llama 3.2, Gemma 3, Qwen3, Mixtral, Phi-4, OLMo 2,
Granite, TinyLlama, more SmolLM2 sizes, GGUF conversions and community ancestry.
Gated config requests remain recorded as unavailable; no access token was used.

The public Llama and Gemma HTML cards were reviewed where revision-pinned raw
cards were gated. Those claims link to the public page instead of pretending a
pinned card was inspected. Llama 3.2 pruning and distillation are distinguished
from independent pretraining; teacher identities do not establish an exact pruned
weight parent. A mixture-of-experts architecture does not establish a weight merge.
