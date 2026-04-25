# Monorepo Starter TODO

This file tracks current execution priorities for the demo repo.

Validation can be done by a human operator or by an agent via container execution (`docker exec`) and terminal automation (`tmux send-keys`).

## 1) Workflow: `01-greenfield-webapp-url-shortener`

- [ ] Read the initial requirements and identify the minimum user-visible outcome the feature is supposed to achieve.
- [ ] Translate those ambiguous requirements into a first product spec that captures intent, scope, and non-goals in a human-readable form.
- [ ] Decide which parts of that product spec actually belong in separate technical specs because they represent independent internal design decisions.
- [ ] Create the product spec in the tooling database, add its description, and give it a stable slug for navigation and export.
- [ ] Create the technical specs, link them to the product spec, and simplify the product spec so it stays readable at the right level of abstraction.
- [ ] Create the first product and technical acceptance criteria, including intent, review mode, risk level, and concerns/facets where relevant.
- [ ] Export the current spec tree into deterministic Markdown so the state becomes portable, reviewable, and committable.
- [ ] Commit that exported spec snapshot as first-class project history with a human-readable Context/Why/Verify message.
- [ ] Initialize the application scaffold, database, and basic project structure, then commit that bootstrap with clear Context/Why/Verify.
- [ ] Implement the smallest vertical slice for one product AC, usually the happy path for creating a short URL.
- [ ] Create the first executable plan for that AC, including steps, assertions, and observed objects such as UI output and `urls` table state.
- [ ] Run the plan through the runtime, collect evidence, and inspect whether the behavior matches the AC intent.
- [ ] Record a review decision for the run, then commit the implementation once the AC is actually green.
- [ ] Repeat the same loop for remaining product and technical ACs, choosing the cheapest trustworthy validation surface for each one.
- [ ] After the feature is stable, link ACs to code artifacts, add initial code-intel indexing, and compute blast radius from changed files or symbols.

## 2) Crate-by-crate progress

Each crate has a separate progress file under `docs/progress/crates/`.

- [ ] `blast-radius` -> `docs/progress/crates/blast-radius.md`
- [ ] `codeintel-core` -> `docs/progress/crates/codeintel-core.md`
- [ ] `codeintel-scip` -> `docs/progress/crates/codeintel-scip.md`
- [ ] `evidence-core` -> `docs/progress/crates/evidence-core.md`
- [ ] `git-meta` -> `docs/progress/crates/git-meta.md`
- [ ] `plan-ir` -> `docs/progress/crates/plan-ir.md`
- [ ] `review-core` -> `docs/progress/crates/review-core.md`
- [ ] `review-tui` -> `docs/progress/crates/review-tui.md`
- [ ] `runtime-browser-client` -> `docs/progress/crates/runtime-browser-client.md`
- [ ] `runtime-cli` -> `docs/progress/crates/runtime-cli.md`
- [ ] `runtime-core` -> `docs/progress/crates/runtime-core.md`
- [ ] `spec-core` -> `docs/progress/crates/spec-core.md`
- [ ] `spec-store-sqlite` -> `docs/progress/crates/spec-store-sqlite.md`
- [ ] `stc-cli` -> `docs/progress/crates/stc-cli.md`
- [ ] `stc-core` -> `docs/progress/crates/stc-core.md`

## 3) When minimal tooling is ready

- [ ] Once `spec/ac/plan/e2e/review/stc` minimal loop is stable, move specs from scenario-level docs into crate-level specs/tests and maintain them with each crate.

## 4) CLI boilerplate foundation (architecture-first)

- [ ] Add shared command routing pattern (`clap` command map + thin dispatch in `main.rs` -> `lib.rs`).
- [ ] Add shared error mapping policy (domain errors -> stable exit codes + user-safe messages).
- [ ] Add shared log initialization and default log format across CLIs.
- [ ] Add shared output mode support (`--output text|json`) with deterministic machine-readable JSON.
- [ ] Define how much shared code lives in a common crate vs per-CLI implementation details.

### 4.1) Optional capabilities (not required for every tool)

- [ ] Workspace detection helper should be optional and tool-specific (not global mandatory behavior).
- [ ] SQLite helpers should be optional and used only where persistence is required (for example spec/review/runtime stores).
- [ ] Editor-launch helper should be optional and wired only in commands that need interactive text editing (`spec describe`, review notes, commit notes).

## 5) Test strategy for interactive/multi-runtime tooling

- [ ] Add unit + integration test skeleton for command parsing, error mapping, and text/json output snapshots.
- [ ] Define E2E test harness for git-interactive flows using temporary repos and scripted terminal interaction.
- [ ] Define E2E test harness for Playwright/runtime flows (headed and headless profiles, evidence capture assertions).
- [ ] Define E2E test harness for SCIP/indexing flows with fixture repos and deterministic output checks.
- [ ] Add CI-friendly smoke profile that runs minimal trustworthy checks for spec/ac/plan/e2e/review/stc loop.

## 6) Solo execution workflow (bd)

- [ ] Adopt and iterate `docs/workflow-solo-bd.md` as the default solo development workflow.
- [ ] Initialize `bd` in this repository and map `todo.md` items into beads hierarchy.
- [ ] Enforce `Context/Why/Verify` commit body for implementation commits.
- [ ] Run periodic self-review batches (10-20 commits) with explicit verification notes.
