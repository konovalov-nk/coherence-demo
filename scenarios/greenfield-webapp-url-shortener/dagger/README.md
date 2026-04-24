# Dagger wrapper for greenfield URL shortener demo

This is a **starter skeleton** for a Dagger-based scenario wrapper.

It is intentionally small. The goal is to provide a reproducible entrypoint for the scenario without turning Dagger into the source of truth.

## Suggested role of this module

- prepare a reproducible environment for the scenario
- expose scenario docs / notebook path
- later: boot Postgres, app services, browser worker, or fixture repos
- later: offer one-call demo entrypoints for local or CI use

## Important

This directory is **not** meant to own the business workflow.
The real source of truth should still be your monorepo CLIs and artifact model.

## After dropping this into the monorepo

From this directory:

```bash
dagger develop --sdk=python
```

That should generate/update the Python SDK scaffolding for the module and make the module ready for local development.

Then inspect the module with something like:

```bash
dagger functions
dagger call overview
dagger call notebook-path
```

## Current functions

- `overview` — returns a short description of the scenario
- `requirements` — returns the scenario requirements text
- `workflow` — returns the workflow markdown text
- `notebook_path` — returns path to the demo notebook inside the repo
