# High Inference — Germination

Find your strain. Locally grown. Open weights.

## Scope and sequence

Phase 1 is a local, deployable modular monolith: Rust/Axum, Askama SSR, HTMX,
SQLx/SQLite. Import a bounded, real Hugging Face collection; expose a polished
homepage, bookmarkable directory, taxonomy reference and source-backed profiles.
Provide health/readiness, migrations, CLI ingestion/validation, offline snapshots,
container packaging, Nix development, tests and release tooling. No paid service,
model inference, model weight downloads, account system or production deployment.

1. Inspect official API, model cards, configs and lineage gaps; capture real fixtures.
2. Model independent technical classifications, evidence and typed edges.
3. Implement transactional import and restartable conditional synchronization.
4. Build the homepage, URL-driven directory and individual profiles.
5. Test data integrity, ingestion, route contracts and rendering; inspect desktop/mobile.

## Modules

- `domain`: models, canonical taxonomy, facts, relationships and validation.
- `ingestion`: provider trait, Hugging Face transport and deterministic normalization.
- `storage`: migrations, transactional upsert, snapshots, persistent synchronization
  state and separately stored manual fact overrides.
- `services`: curated-scale filtering, sorting and projection into page views.
- `web`: Axum handlers, Askama views, basic versioned read API and SVG specimens.
- `discovery`: bounded, configurable Hub listing queries producing candidate IDs
  for human review; no database access or automatic taxonomy claims.
- CLI: serve, discover, import, sync, validate, override. Same services as the web app.

SQLite WAL, foreign keys, busy timeout; no compile-time database connection needed.
The small curated collection is filtered in memory after database retrieval. Scale
queries/indexes and full-text search in Phase 2, before expanding ingestion volume.

## Data and evidence

A repository is a registry entry, not a claim that all its files are one checkpoint
or one quantization. Stable IDs derive from the exact Hugging Face repository ID.
A snapshot captures API JSON, fetched time, ETag and revision-pinned config JSON.
Repository creation is NOT a release date. Config max_position_embeddings is a
configured context limit, NOT an independently validated useful context length.
Safetensors parameter totals describe indexed tensors, not active MoE parameters.
GGUF variants cannot be assigned a single bit width or runtime memory budget.

Facts retain value, evidence kind, source and explanation. Evidence kinds:
provider_reported, developer_reported, estimated, community_observed, measured.
Verification is independent: source_reviewed is not empirical validation. Missing
facts remain null/Unknown. No benchmark or behavioral scores are generated.
Manual overrides live separately and win over subsequent automated imports.

Canonical classifications are multi-valued: pretrained, merged, adapted,
distilled, quantized, original_weights, pruned, redistributed, consumer_suitable.
Display aliases never replace API terminology. No base-model field does NOT prove
independent pretraining. Safetensors does NOT prove uncompressed/original weights.
Consumer suitability requires explicit hardware assumptions; no automatic Homegrown
badge in Phase 1. Classification inheritance is not inferred through arbitrary edges.

Relationships point from the derived model to its source. `distilled_from` denotes
knowledge transfer, while `fine_tuned_from`, `merged_from`, etc. denote weight
ancestry. `teacher_of` is the inverse presentation of `distilled_from`, not a
second independent edge. Each edge records source, evidence, discovery date,
confidence and verification. External parents may exist without a local profile.
Names alone never establish a relationship. An untyped base-model declaration is
preserved as `base_model_unspecified`, not silently promoted to fine-tuning.

## Ingestion and operational boundaries

A provider trait returns source snapshots. Hugging Face fetches metadata only,
then config at the returned commit SHA. Use ETag/If-None-Match where supported,
a persistent freshness window, bounded retry/backoff for 429/5xx, and per-model
transactions. Failed items retain prior good data and a persistent error; the next
sync retries failures. Successful fresh items are skipped on resume. Optional
config fetch failure is surfaced in provenance, never a reason to fabricate data.
Read URLs are provider-constructed from validated repository IDs; users cannot
supply arbitrary server fetch URLs. Public routes cannot trigger ingestion.

## Later phases

Phase 2: expandable genealogy graph, deeper breeder profiles, advanced filters
(active parameters, modality, benchmark coverage, ancestry), complete traversal API.
Phase 3: hardware estimator with weight/KV/runtime components and backend/context
assumptions; comparison tools. Phase 4: deployment, refresh scheduling, scaling,
corrections and benchmark integrations. No fake controls for unimplemented phases.
