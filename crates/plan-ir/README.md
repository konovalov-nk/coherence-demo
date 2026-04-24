# plan-ir

Runtime-agnostic executable plan IR.

Intended subtree root: `crates/plan-ir`.

## Purpose

This crate defines the portable plan schema used by all runtimes.

It should model:

- steps
- assertions
- observed objects
- fixture references
- runtime kind

## Must own

- typed plan structures
- serialization/deserialization
- validation helpers for plan shape

## Must not own

- browser execution logic
- CLI execution logic
- evidence storage
- spec persistence

## First example it must support

A browser plan for the URL shortener happy path:

- open page
- fill URL field
- submit form
- wait for result
- observe `urls` table before/after
- attach assertions
