# Implementation order

This document defines the order in which the monorepo should be built.

The goal is not to finish all packages. The goal is to prove value as early as possible with the fewest moving parts.

## Phase 0 — establish contracts

### 0.1 `plan-ir`
Build first.

Reason:
Everything else depends on a stable representation for executable plans.

Must provide:

- runtime-agnostic step schema
- assertion schema
- observed object schema
- serialization format
- simple example plan files

Done when:

- a plan for the URL shortener happy path can be represented cleanly
- a plan can be serialized and loaded without ambiguity

### 0.2 `spec-core`
Build in parallel or immediately after `plan-ir`.

Must provide:

- `Spec`
- `AcceptanceCriterion`
- minimal linking between spec and AC

Done when:

- one URL shortener spec and three ACs can be represented in code

### 0.3 `evidence-core`
Build early.

Must provide:

- evidence bundle structure
- object snapshots
- assertion result records
- step event records

Done when:

- a run can produce a single reviewable evidence object

## Phase 1 — persistence

### 1.1 `spec-store-sqlite`
Must provide:

- create/list/show/update spec APIs
- create/list/show AC APIs
- simple plan persistence or cross-reference hooks

Done when:

- the first spec and ACs can be stored and retrieved

## Phase 2 — runtime orchestration

### 2.1 `runtime-core`
Must provide:

- run lifecycle orchestration
- adapter traits
- run result assembly
- assertion evaluation hooks

Done when:

- a dummy adapter can execute a simple plan and produce a run bundle

### 2.2 `runtime-browser-client`
Must provide:

- a protocol for sending plans to the browser worker
- step event intake
- evidence intake
- final run status handling

Done when:

- Rust can invoke the browser worker and receive a valid evidence bundle

### 2.3 `apps/browser-worker`
Must provide:

- Playwright worker entrypoint
- execution of a constrained browser plan
- screenshot capture
- minimal DOM/accessibility state capture
- return of step/evidence/assertion events

Done when:

- AC-1 for the URL shortener can be executed end-to-end through the worker

## Phase 3 — review

### 3.1 `review-core`
Must provide:

- review bundle assembly
- review decision model
- failure classification model

Done when:

- the system can package a run into something a human can inspect

### 3.2 `review-tui`
Must provide:

- show current step
- show final status
- show captured object state before/after
- show screenshots and assertion summary where practical
- record approve/reject decision

Done when:

- a human can inspect one run without reading raw logs manually

## Phase 4 — git linkage

### 4.1 `git-meta`
Must provide:

- parsing of commit metadata conventions
- linking commit messages to spec IDs and AC IDs
- extraction of changed files

Done when:

- a commit can be linked to a spec and list verification ACs

### 4.2 `stc-core` / `stc-cli`
For the workflow engine MVP, only minimal integration is required.

Must provide:

- commit message conventions compatible with spec/AC linking
- basic commands or examples that support the URL shortener workflow

Done when:

- the example workflow can show spec-first commits and verification references

## Phase 5 — initial blast radius

### 5.1 `codeintel-core`
Build manual file linking first.

Must provide:

- link files to specs and/or ACs
- list links
- map changed files to linked specs

Done when:

- a diff can identify potentially affected specs and ACs without SCIP

### 5.2 `blast-radius`
Must provide:

- changed files -> affected specs
- affected specs -> candidate AC reruns

Done when:

- a simple report can say which ACs to rerun after a file change

## Phase 6 — advanced code intelligence

### 6.1 `codeintel-scip`
This is explicitly later.

Must provide:

- ingest SCIP indexes
- map files/symbols to known spec links
- enable more precise blast-radius analysis

Done when:

- changed files/symbols can refine rerun suggestions better than manual file links alone

## Explicit "not yet"

The following are not required before the MVP is proven:

- autonomous code repair
- plan self-healing in the main path
- legacy decomposition workflow
- technical spec decomposition
- broad performance/security analysis
- complex UI
- symbol-precise blast radius

## Guiding rule

If a package does not help prove the first closed loop, it is probably not the next thing to build.
