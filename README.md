# High Inference

**Find your strain.** Locally grown. Open weights.

An open-weight model discovery and genealogy field guide with a botanical,
dispensary-inspired identity. Technical facts stay technical; the playful names
are a presentation layer. This is Phase 1, **Germination**.

## Run locally

```sh
nix develop              # reproducible toolchain; requires flakes enabled
make dev                 # import real metadata snapshots and serve localhost:3000
```

Or, with Rust/Cargo installed:

```sh
cargo run --locked -- import
cargo run --locked -- serve --bind 127.0.0.1:3067 --base-url http://127.0.0.1:3067
```

The first launch creates `var/highinference.sqlite` and applies migrations.
Import is explicit: the server never invents seed data or downloads models at
startup. The included 48 snapshots were captured from public Hugging Face APIs
on November 30, 2026. No model weights are downloaded, loaded or executed.

## What works

- Editorial homepage, botanical specimen illustrations, responsive light/dark UI.
- Search and filters for classification, breeder namespace, architecture, license,
  file format, indexed parameter count and configured context length.
- HTMX pagination and filtering, URL state, plain HTML form fallback.
- Profiles with source/revision links, fact provenance, overlapping classifications,
  documented parents and separate teacher relationships.
- Taxonomy field guide and breeder directory (namespace identity, not verified bios).
- JSON read API, sitemap, health/readiness, structured logging, graceful shutdown.
- Real-metadata offline import and incremental, resumable Hugging Face sync.
- SQLite migrations and manual fact overrides that survive automated imports.

## Data operations

```sh
cargo run --locked -- import
cargo run --locked -- sync             # six-hour freshness window; retry failed items
cargo run --locked -- sync --force     # conditionally revalidate every curated item
cargo run --locked -- validate
cargo run --locked -- override Qwen/Qwen2.5-1.5B context_length 131072 \
  --source 'https://huggingface.co/Qwen/Qwen2.5-1.5B/blob/main/config.json' \
  --evidence 'Reviewed max_position_embeddings in the linked configuration.'
```

`data/curated.txt` is the bounded import list (maximum 100 entries/run).
`data/curation.json` contains separately reviewed, revision-linked card claims.
Adding an ID does not automatically imply a taxonomy label or parent relationship.
The provider abstraction and normalization are separate so other sources can be
added without changing the web application.

Sync retains source snapshots and errors in the database. HTTP 429/5xx responses
get bounded retries, respecting Retry-After; long waits defer that item to a later
run. Optional configs can be missing; their status is retained in the record.
Conditional 304s reuse stored data. No credentials or paid API are needed.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `DATABASE_URL` | `sqlite://var/highinference.sqlite` | Persistent SQLite file |
| `BIND` | `127.0.0.1:3000` | HTTP listen address |
| `BASE_URL` | `http://127.0.0.1:3000` | Canonical HTTP(S) origin |
| `RUST_LOG` | `highinference=info,tower_http=info` | Structured log filtering |

## Checks and packaging

```sh
make check       # format, Clippy, unit/integration tests
make build       # optimized binary
make container   # Docker image
make release     # verified local DateVer tag; never pushes or deploys
```

DateVer is `YYYYMMDD.0.N` in UTC for Cargo compatibility. Update Cargo.toml,
Cargo.lock and the Nix package version together before a release. The release
command requires a clean, reviewed main branch and does not publish to crates.io.

See [architecture](docs/architecture.md), [metadata research](docs/metadata-research.md),
[API](docs/api.md), [deployment](docs/deployment.md), and
[validation/limitations](docs/validation.md).

## Where this goes next

Phase 2 adds interactive genealogy, deeper breeder profiles, traversal endpoints
and advanced filtering. Phase 3 adds transparent hardware estimates and model
comparisons. Phase 4 covers production operations and ongoing refresh.

No benchmark measurements, behavioral ratings or guaranteed hardware fit are
claimed by this release. The homepage's “recently tended” section sorts captured
repository modifications, not release dates. Unrecorded harvest dates are unknown.
A repository may bundle multiple GGUF precisions; “GGUF” is not a quantization
level. Open weights do not imply a permissive or commercial-use license.

Please infer responsibly.

## Search analytics

Production pages load GoatCounter from `stats.highinference.dev`. Completed directory
searches and filter/sort changes count as page views with their query parameters;
typing waits 400 ms, repeated submissions of the same results URL are deduplicated,
and failed requests are not counted. Back/Forward restores count the restored URL.
Local previews do not load analytics. Run `node tests/js/analytics.mjs` to check this
behavior. Release `v20261130.0.2` contains this static asset update; the Rust binary
remains version 20261130.0.0. Deployment uses the pinned release in `pond-nix` via
`make deploy`; the preceding `v20261130.0.1` artifact remains available for rollback.
