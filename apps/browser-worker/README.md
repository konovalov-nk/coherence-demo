# browser-worker

Playwright-based worker that executes browser plans and returns structured evidence.

This is intentionally separated from Rust:

- Rust remains the source of truth for specs, plans, runs, and evidence
- TypeScript/Playwright drives the browser because that ecosystem is first-class and practical

## Purpose

Consume a plan, execute it in a browser, emit step and evidence events.

## Intended contract

Input:

- run ID
- plan JSON
- runtime config
- fixture handles / observation config

Output:

- step events
- evidence artifacts
- assertion outcomes
- final run status

## Must not own

- canonical run storage
- spec semantics
- review decisions

## First example it must support

Execute AC-1 for the URL shortener:

- navigate to the page
- fill the URL input
- submit
- capture screenshot(s)
- emit final page state and relevant evidence
