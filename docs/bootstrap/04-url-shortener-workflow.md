# URL shortener workflow

This document is the first reference scenario for the workflow engine.

It is not just an app demo. It is the canonical example used to shape package APIs, runtime behavior, review UX, and artifact boundaries.

## Initial prompt

The starting requirement is deliberately small and ambiguous:

> "You need to build a web service where you can submit a URL, and as a response receive a short URL. If you open short URL in a browser, it redirects you to full URL."

## Why this scenario

The URL shortener is a good first scenario because it is small, but still exercises:

- user-facing input
- validation
- persistence
- response rendering
- browser-visible behavior
- redirect behavior
- observable object state changes

## Greenfield workflow outline

### Step 1 — read the prompt and shape initial product intent

The engineer begins from the ambiguous requirement and drafts the first product spec.

The first spec should stay small and avoid overthinking.

Constraints for the first version:

- 1 product spec
- no more than 3 initial ACs
- no technical spec decomposition yet
- no more than the minimum domain model needed to deliver behavior

### Step 2 — write initial product spec

The first product spec should capture:

- problem
- goal
- intent
- minimal scenarios
- non-goals
- first acceptance criteria

The engineer may also record rationale for platform choice.

Example rationale:

- choose Elixir/Phoenix because the app is CRUD-like, scaffolding is fast, and the runtime model is attractive for scalable web services

This rationale should be attached to the spec or linked through implementation notes so it does not vanish into chat history.

### Step 3 — initialize repository and early commits

After the first spec is written:

- commit the initial spec using stacked-commits conventions
- initialize the app skeleton
- commit the project structure with explicit links back to the spec

These early commits should explain not only what changed but why the project started in this shape.

### Step 4 — define first acceptance criteria

Only three ACs are required first.

#### AC-1 create short URL successfully

Intent:
User submits a valid URL and receives a usable short URL.

Observed objects:

- rendered form / response
- `urls` table before run
- `urls` table after run

Assertions:

- request succeeds
- exactly one new row exists in `urls`
- `short` value is non-empty
- returned short URL corresponds to persisted row

#### AC-2 reject invalid URL

Intent:
User submits invalid input and the system refuses it cleanly.

Observed objects:

- rendered error state
- `urls` table before run
- `urls` table after run

Assertions:

- validation error is visible
- no new row is inserted

#### AC-3 redirect works

Intent:
Opening a short URL redirects to the original destination.

Observed objects:

- browser URL / navigation trace
- redirect response metadata if available
- relevant `urls` row

Assertions:

- short URL is routable
- browser lands on original target

## Plan model for the browser runtime

Plans must be explicit and constrained.

The runtime should not execute vague natural-language commands directly.

Example shape:

- navigate to page
- fill field
- click button
- wait for state
- assert rendered result
- observe object snapshots

The plan is separate from assertions and separate from evidence.

## Runtime expectations

The runtime must support:

1. starting from a known app/database state
2. executing plan steps in order
3. capturing observed objects before and after important transitions
4. collecting evidence
5. producing a result bundle for review

For the URL shortener, the most important observed object is the `urls` table.

## Review experience

The review experience should make it easier for a human to verify an AC than reading code diffs.

The human should be able to inspect:

- the AC text
- the current or completed step list
- the browser state or replay
- `urls` table before/after
- final assertions
- any visible error state

The ideal effect is:

> the human can immediately see if the behavior is correct or leaves a mess.

## Commit conventions in this scenario

Commits should reference the spec and, where useful, the ACs being enabled or verified.

A commit message should eventually be able to say:

- why this change exists
- which spec it belongs to
- which ACs verify it

## Next extension after this workflow

Only after the greenfield browser workflow is proven should the system expand to:

- CLI runtime examples, such as `stc init`
- manual file links between specs and code
- blast-radius reporting
- later SCIP ingestion

This workflow is the anchor that all early package design should serve.
