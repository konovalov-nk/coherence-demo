# Package map

## Rust crates

- `stc-core` — shared stacked-commits domain model
- `stc-cli` — CLI entrypoint for stacked commits
- `spec-core` — spec / AC / review domain model
- `spec-store-sqlite` — SQLite persistence layer for specs and run metadata
- `plan-ir` — runtime-agnostic executable plan structures
- `evidence-core` — evidence bundle structures and helpers
- `runtime-core` — runtime orchestration + adapter traits
- `runtime-cli` — CLI runtime adapter
- `runtime-browser-client` — Rust-side client/protocol types for browser worker
- `review-core` — review models and review bundle construction
- `review-tui` — terminal UI for watching or replaying runs
- `codeintel-core` — codeintel link model
- `codeintel-scip` — SCIP ingestion + mapping
- `blast-radius` — changed files/symbols -> affected specs / ACs
- `git-meta` — commit metadata parsing, spec/AC link extraction

## TypeScript app

- `apps/browser-worker` — Playwright worker that executes browser plans and emits evidence
