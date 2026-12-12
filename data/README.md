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

## Discovery review — 2026-12-12

Reviewed 50 candidates from the first bounded discovery run and approved 44,
bringing the curated collection to 92 repositories. The per-repository decisions
and pinned card URLs are in `reviews/2026-12-12.json`. New snapshots were captured
on December 12; the original fixtures retain their November capture dates.

The additions cover Bilge MLX conversions, vocabulary-pruned Gemma GGUFs,
Aegis-SecOps, Hindsight fine-tunes and conversions, and community Qwen GGUFs.
Descriptions and reviewed transformation claims are in `curation.json`.
Benchmark and runtime claims remain unverified; no weights were downloaded or run.

Six candidates were deferred: two demo/checkpoint-provenance gaps, an incomplete
adapter card with no declared license, ONNX and custom zmoe packaging that the
current format detector cannot represent accurately, and unclear redistribution
attribution. Missing GGUF config.json files remain explicit unknowns.

The production import batch is retained under
`/app/var/reviewed-20261212` in the container. Until a release includes the expanded
curated list, refresh the additional entries on Pond with:

```sh
sudo docker exec highinference highinference sync \
  --list /app/var/reviewed-20261212/approved.txt \
  --curation /app/var/reviewed-20261212/curation.json
```

The image's default list still refreshes the original 48. The local curated list
and fixtures include all 92 for the next release.

The public Llama and Gemma HTML cards were reviewed where revision-pinned raw
cards were gated. Those claims link to the public page instead of pretending a
pinned card was inspected. Llama 3.2 pruning and distillation are distinguished
from independent pretraining; teacher identities do not establish an exact pruned
weight parent. A mixture-of-experts architecture does not establish a weight merge.
