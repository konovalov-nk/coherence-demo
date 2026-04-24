# spec-core

Spec / AC domain types.

Intended subtree root: `crates/spec-core`.

## Purpose

This crate defines the core product-intent artifacts:

- `Spec`
- `AcceptanceCriterion`
- supporting enums and linking primitives

## Must own

- domain structures for specs and ACs
- validation for required fields
- linking between spec and AC IDs

## Must not own

- SQLite persistence
- runtime execution
- browser or CLI concerns

## First example it must support

One URL shortener product spec with three ACs:

- create short URL successfully
- reject invalid URL
- redirect works
