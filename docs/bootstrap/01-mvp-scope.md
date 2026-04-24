# MVP scope

This file defines the exact scope for the first meaningful demo. Its purpose is to prevent architecture drift and to give agents a hard boundary.

## Primary demo scenario

The first canonical scenario is a small greenfield web app: a URL shortener.

The initial user-facing requirement is intentionally simple and ambiguous:

> "You need to build a web service where you can submit a URL, and as a response receive a short URL. If you open short URL in a browser, it redirects you to full URL."

The workflow engine monorepo is built in parallel with this app and must support this scenario first.

## MVP goal

Prove one closed loop where a human can go from spec text to executable acceptance criteria to reviewable evidence.

The first MVP is successful if it can demonstrate:

1. one product spec for the URL shortener
2. three acceptance criteria
3. executable plans for those ACs
4. browser runtime execution
5. evidence collection including before/after object state
6. a review surface for a human to inspect the run
7. commit metadata linking work back to spec and AC identifiers

## Acceptance criteria for the monorepo MVP

The monorepo MVP itself is done when:

- a spec can be stored locally
- an AC can be linked to that spec
- a plan can be stored and executed
- a run produces structured evidence
- a human can inspect the result and record a decision
- the system can link changed files to the spec manually

## First three URL shortener ACs

The first demo should implement only these three ACs:

### AC-1: create short URL successfully

- user submits a valid URL
- system persists a new mapping
- system returns a short URL
- evidence shows the change in the `urls` table before and after

### AC-2: reject invalid URL input

- user submits invalid input
- system rejects it with a clear error
- no row is inserted into `urls`
- evidence shows that state remained unchanged

### AC-3: redirect short URL correctly

- user opens a short URL in a browser
- system redirects to original URL
- evidence shows the redirect target and any relevant response metadata

## What is explicitly out of scope for v0

The MVP must NOT try to solve all future architecture problems.

Out of scope:

- autonomous code fixing
- automatic plan mutation in the main path
- legacy-project decomposition workflow
- symbol-level blast radius
- full SCIP dependency analysis
- infra specs
- performance/security scoring beyond simple placeholders
- a large web dashboard
- generalized support for every runtime type
- a broad plug-in ecosystem

## What is allowed as a simplification

The MVP may use:

- manual file links between specs and code
- simple JSON files or SQLite rows for stored examples
- a minimal browser-only review surface
- a Rust TUI or simple local HTTP server instead of a full frontend app
- a TypeScript Playwright worker for browser execution

## Non-goals for the first iteration

The first iteration is not trying to prove:

- that the architecture is complete
- that every artifact type is fully normalized
- that agents can work autonomously without human guidance
- that all workflows can be generated from natural language alone

The first iteration only needs to prove:

> one feature can travel through the artifact chain and remain understandable to a human.
