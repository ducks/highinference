# Phase 1 validation

- Eight Rust integration tests pass: ingestion, provenance, classification,
  resumability, manual overrides, filtering, HTML routes and JSON API.
- Cargo format and Clippy checks passed during implementation.
- Headless Chromium checked incremental filtering, shareable query strings,
  mobile layouts, and persistent dark mode.
- The production container builds successfully and uses UID 10001.
- The Nix development flake is locked and its package evaluates; a full Nix
  application build has not been performed. Production uses the container.

The curated registry contains 16 real Hugging Face repositories. Unavailable
benchmark scores, release dates, hardware requirements and other facts remain
explicitly unknown. Recursive genealogy endpoints and hardware estimates are
future work. See deployment.md for production verification.
