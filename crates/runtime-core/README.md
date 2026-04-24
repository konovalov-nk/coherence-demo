# runtime-core

Runtime orchestration + adapter traits.

Intended subtree root: `crates/runtime-core`.

## Purpose

This crate is the orchestrator for runs.

It should coordinate:

- world setup
- plan execution through an adapter
- evidence collection
- assertion evaluation hooks
- final run assembly

## Must own

- runtime adapter traits
- run lifecycle structures
- orchestration entrypoints

## Must not own

- Playwright-specific logic
- arbitrary shell execution details
- SQLite persistence

## First example it must support

Run one browser plan against the URL shortener scenario and assemble a reviewable run bundle.

## Design notes

- `docs/runtime-adapter-strategy.md` - Cross-platform runtime strategy (web/cli/mobile), evidence model, and local-vs-matrix execution modes.
