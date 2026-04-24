# Architecture

This document defines package responsibilities, boundaries, and core data flow.

## Monorepo shape

The monorepo is split into Rust crates for the durable artifact system and a TypeScript worker for browser automation.

### Rust side

- `stc-core` / `stc-cli` — stacked commits workflows and git metadata helpers
- `spec-core` — core spec and acceptance criterion domain types
- `spec-store-sqlite` — SQLite persistence for specs and related artifacts
- `plan-ir` — runtime-agnostic executable plan schema
- `runtime-core` — orchestration, run lifecycle, adapter traits
- `runtime-cli` — constrained CLI/container runtime adapter
- `runtime-browser-client` — Rust-side browser worker protocol client
- `evidence-core` — evidence types, object snapshots, artifacts, assertion results
- `review-core` — review models and review bundle assembly
- `review-tui` — initial local human review surface
- `codeintel-core` — file/spec/AC linkage and blast-radius primitives
- `codeintel-scip` — future SCIP ingestion and mapping layer
- `blast-radius` — change impact analysis
- `git-meta` — commit metadata parsing and verification helpers

### TypeScript side

- `apps/browser-worker` — Playwright-driven browser executor that consumes plan JSON and emits structured evidence

## Architecture principle

Rust owns the source of truth.

TypeScript owns browser execution ergonomics.

That means:

- plans are defined in Rust-side schemas
- runs are tracked in Rust-side models
- evidence is normalized on the Rust side
- the browser worker is a runtime adapter, not the system of record

## Canonical artifact graph

The minimum graph for v0:

- `Spec`
- `AcceptanceCriterion`
- `Plan`
- `Run`
- `Evidence`
- `ReviewDecision`
- `CommitLink`

## Core data model

### Spec

Represents product intent.

Fields should include:

- `id`
- `title`
- `level`
- `status`
- `problem`
- `goal`
- `intent`
- `scenarios`
- `non_goals`
- `linked_files`

### AcceptanceCriterion

Represents one reviewable behavior slice.

Fields should include:

- `id`
- `spec_id`
- `title`
- `intent`
- `preconditions`
- `expected_outcomes`
- `invariants`
- `risk_level`
- `review_mode`

### Plan

Represents executable steps for a specific runtime.

Fields should include:

- `id`
- `ac_id`
- `runtime_kind` (`browser`, `cli`)
- `steps`
- `observed_objects`
- `fixtures`
- `assertions`

### Run

Represents one execution of a plan against a specific code/spec/environment state.

Fields should include:

- `id`
- `plan_id`
- `commit_sha`
- `spec_version`
- `fixture_version`
- `runtime_version`
- `started_at`
- `finished_at`
- `status`

### Evidence

Represents what happened and what was observed.

Fields should include:

- `run_id`
- `step_events`
- `object_snapshots_before_after`
- `assertion_results`
- `logs`
- `screenshots`
- `network_records`
- `notes`

### ReviewDecision

Represents human judgment after inspecting evidence and/or replay.

Fields should include:

- `run_id`
- `decision`
- `reason`
- `classified_failure_source`
- `reviewer`
- `timestamp`

## Runtime model

Every runtime adapter should implement the same conceptual lifecycle:

1. prepare world state
2. execute steps
3. observe configured objects
4. collect evidence
5. evaluate assertions
6. assemble a review bundle

## Important separations

These concepts must stay separate:

### Plan vs Assertions

Plan describes actions.
Assertions describe what must be true.

Do not make runtime steps silently decide correctness.

### Execution vs Evidence

Execution is what the system did.
Evidence is what the system captured.

Do not assume a successful step implies the business behavior is correct.

### Auto verdict vs Human review

The system may produce a pass/fail evaluation.
The human review layer decides whether the artifact is trusted and approved.

## Package boundaries

### `spec-core`
Owns domain types for specs and ACs.
Must not own runtime execution or SQLite storage.

### `spec-store-sqlite`
Owns storage and queries.
Must not own orchestration logic.

### `plan-ir`
Owns schema for portable executable plans.
Must not know how browser or CLI adapters actually execute steps.

### `runtime-core`
Owns orchestration.
Must not know browser-driver internals.

### `runtime-cli`
Owns constrained CLI execution.
Must not expose arbitrary shell by default.

### `runtime-browser-client`
Owns protocol to talk to the browser worker.
Must not become a second source of truth for run state.

### `evidence-core`
Owns evidence normalization.
Must not own review decisions.

### `review-*`
Owns playback/review UX and review records.
Must not own raw runtime execution.

### `codeintel-*`
Owns file/spec/symbol relationships and blast-radius support.
Must not own spec semantics.

## First implementation rule

Before any advanced features, the architecture must support one closed loop:

`Spec -> AC -> Plan -> Run -> Evidence -> ReviewDecision`

Nothing should be allowed to complicate the architecture before this loop is demonstrated end-to-end.
