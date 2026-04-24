# Greenfield URL shortener workflow

This document is the canonical human-readable walkthrough for the scenario.

## Goal

Start from ambiguous requirements and walk all the way to:

- product spec
- ACs
- plans
- runs
- evidence
- review decisions
- linked code files
- blast radius query

## Scenario outline

1. Read `requirements.md`
2. Create one minimal product spec (`PRODUCT-1`)
3. Create 3 initial ACs:
   - `AC-1`: create short URL successfully
   - `AC-2`: reject invalid input
   - `AC-3`: redirect works
4. Initialize stacked-commits metadata
5. Bootstrap Phoenix app
6. Define plans + assertions
7. Execute plans through runtime
8. Inspect evidence + approve or reject
9. Commit implementation slices with spec/AC references
10. Add file links
11. Ingest SCIP later
12. Ask blast-radius questions

## Core CLI surface

```bash
spec create ...
spec describe ...
spec ac create ...
spec plan create ...
spec plan step add ...
spec assertion add ...

stc init
stc commit

runtime env up ...
runtime run ...
runtime evidence list ...
runtime evidence show ...

review open ...
review watch ...
review decide ...

codeintel link file ...
codeintel scip index ...
codeintel scip ingest ...
codeintel blast-radius ...
```

## Intended outcome

The point of this scenario is **not** just to build a URL shortener.
The point is to demonstrate the end-to-end artifact chain in a compact greenfield project.
