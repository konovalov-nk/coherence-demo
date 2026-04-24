# Architecture spine

Canonical chain:

`Spec -> AcceptanceCriterion -> Plan -> Run -> Evidence -> ReviewDecision -> Commit`

## Core ideas

- `spec-core` models intent and traceability.
- `plan-ir` models portable executable plans.
- `runtime-core` orchestrates setup, execution, evidence collection, assertion evaluation.
- `runtime-cli` and `browser-worker` are runtime adapters.
- `evidence-core` stores what happened.
- `review-*` surfaces help humans inspect behavior.
- `codeintel-*` + `blast-radius` answer "what changed and what should be rerun?"

## Runtime contract

A runtime should provide:

1. world setup
2. step execution
3. object observation
4. evidence collection
5. assertion results
6. optional replay / step-through

## First MVP

Prove one browser loop for a URL shortener:

- create short URL
- reject invalid URL
- redirect works

Only then expand.
