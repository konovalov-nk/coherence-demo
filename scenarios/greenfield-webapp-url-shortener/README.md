# Greenfield webapp: URL shortener

This scenario pack demonstrates the first MVP workflow for the engineering workflow engine.

It is intentionally small and touches the full artifact chain:

- requirements
- product spec
- acceptance criteria
- executable plans
- runtime runs
- evidence
- review decisions
- commit links
- file links / codeintel / blast radius

## What this pack contains

- `requirements.md` — ambiguous source requirements
- `workflow.md` — canonical greenfield walkthrough
- `notebooks/01-greenfield-webapp-url-shortener.ipynb` — guided demo notebook
- `dagger/` — environment wrapper skeleton for running the demo reproducibly

## Intended use

Drop this directory into the monorepo root, then iterate.

This pack is a **demo wrapper**, not the canonical source of truth.
The real system should still revolve around your core CLIs:

- `spec`
- `stc`
- `runtime`
- `review`
- `codeintel`

The notebook is for friendly guided execution.
The Dagger module is for reproducible environment setup and scenario orchestration.

## First milestone this scenario proves

- one product spec
- three acceptance criteria
- three executable plans
- browser runtime path
- evidence bundle inspection
- human review decision
- initial file links and blast-radius questions
