# Expected artifact chain

This scenario should eventually leave behind artifacts shaped roughly like:

- `PRODUCT-1`
- `AC-1`, `AC-2`, `AC-3`
- `PLAN-1`, `PLAN-2`, `PLAN-3`
- one or more `RUN-*` records per plan
- `EVIDENCE_BUNDLE-*` and child evidence artifacts
- `REVIEW_DECISION-*`
- linked commits
- linked files

## Reviewable objects

For the browser flow:

- page screenshots
- UI text
- redirect target
- `urls` table before/after
- assertion results
- run metadata

## Useful demo talking points

- specs turn ambiguity into deterministic intent
- plans are not freeform code, but constrained executable artifacts
- evidence matters more than pass/fail
- review is easier when humans watch behavior instead of reconstructing intent from diffs
- file links + codeintel make blast radius explicit
