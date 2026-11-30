# High Inference

Rust/Axum, Askama, HTMX, SQLx/SQLite. Build a useful technical registry with a
botanical presentation, not invented model facts. Read docs/architecture.md and
docs/metadata-research.md before changing ingestion or taxonomy.

- `nix develop`, or use the installed Rust toolchain.
- `make dev`: import the checked-in real snapshots, then serve on port 3000.
- `make check`: format check, Clippy and tests. Tests use temporary databases.
- `make sync`: metadata-only public API calls for data/curated.txt.
- Never infer lineage from names or pretraining from a missing parent.
- Preserve manual overrides on reingestion. Keep teacher transfer and weight
  ancestry separate. Unknown facts must remain unknown.
- No production deployment, DNS edits or remote publishing without instruction.
- DateVer uses YYYYMMDD.0.N (UTC) for Cargo. `make release` only tags locally.
