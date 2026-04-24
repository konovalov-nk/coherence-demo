# Runtime Adapter Strategy

## Why this document exists

The runtime layer must support multiple product surfaces:

- terminal and CLI applications
- web applications
- mobile applications

Each surface has different tooling (shell, Playwright, simulators/device farms), but we want one artifact model and one review flow.

This document defines that split.

## Core principle: two execution loops

We treat local feedback and compatibility evidence as separate loops.

### 1) Local loop (fast engineer feedback)

Goal: let an engineer quickly answer "does this work on my machine right now?"

Characteristics:

- can be interactive
- may run on real local browser/terminal/device
- optimized for speed and debuggability
- can include manual checkpoints

### 2) Matrix loop (compatibility evidence)

Goal: prove behavior on a selected platform matrix.

Characteristics:

- automated and reproducible
- runs on configured target combinations (for example `OS x browser x version`)
- captures durable evidence artifacts
- produces deterministic pass/fail outputs for review

Both loops should use the same plan/assertion concepts, but not necessarily the same runtime backend.

## Unified evidence contract

Every adapter should emit a common run/evidence shape so review and TUI layers stay platform-agnostic.

Required outputs (logical contract, not final Rust types):

- run metadata (`run_id`, timestamps, adapter kind, target profile)
- ordered step results (started, finished, status, diagnostics)
- raw logs (`stdout`, `stderr`, tool logs)
- assertions and verdicts
- evidence references (screenshots, video, trace, snapshots, terminal recordings)
- final run verdict and summary

Platform-specific artifacts are allowed as long as they are linked under common evidence fields.

## Adapter model

`runtime-core` owns orchestration contracts.

Concrete adapters implement platform behavior:

- web adapter (Playwright-based)
- cli adapter (shell/PTY-based)
- mobile adapter (simulator/device-farm based)

At orchestration level, adapters should expose the same lifecycle:

1. prepare environment
2. execute steps
3. collect evidence
4. finalize run

## Platform guidance

### Web

- Local loop: headed browser, optional slow mode, optional interactive debug/inspector.
- Matrix loop: automated browser matrix with trace/video/screenshots enabled.
- Typical evidence: trace zip, screenshots, video, console/network logs.

### CLI/Terminal

- Local loop: run commands in real terminal with immediate feedback.
- Matrix loop: deterministic command execution in controlled environments.
- Typical evidence: stdout/stderr, exit codes, terminal session recording, generated files.

### Mobile

- Local loop: emulator/simulator or attached device for quick validation.
- Matrix loop: device pool/farm for representative coverage.
- Typical evidence: screen recording, screenshots, automation logs, crash/system logs.

## Scenario integration (notebook + CLI)

Scenario notebooks should remain explicit about commands and runtime behavior.

Recommended mode switch:

- `DRY_RUN=true`: print intended commands and expected artifacts.
- `DRY_RUN=false`: execute for real and collect evidence.

Notebooks should not become hidden magic. They should show what is run and where evidence is stored.

## Open decisions

- Final Rust trait boundaries and naming for adapter lifecycle.
- Canonical artifact schema for cross-platform evidence indexing.
- Minimum matrix policy per scenario type.
- Interactive session handoff model (for cases where a human must take over temporarily).
