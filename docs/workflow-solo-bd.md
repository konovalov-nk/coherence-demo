# Solo Workflow (bd + Context/Why/Verify)

This workflow is adapted for this repository:

- no CI/CD yet
- no external reviewers yet (self-review only)
- work can be batched and reviewed every 10-20 commits

Primary goals:

1. keep work structurally trackable overnight
2. keep commit history reviewable (`Context/Why/Verify`)
3. preserve a clean state-machine flow per feature

## State machine

Feature state progression:

`new -> context -> plan -> build -> verify -> review -> done`

Back-transitions are allowed:

- `review -> plan`
- `verify -> build`
- `build -> context`

## Branch and issue model

- One feature branch per workflow slice.
- One parent bead per feature.
- Child beads per concrete implementation chunk.
- Dependencies represent required order.

Suggested labels:

- `state:new`, `state:context`, `state:plan`, `state:build`, `state:verify`, `state:review`, `state:done`
- `area:spec`, `area:runtime`, `area:codeintel`, `area:stc`, `area:infra`
- `risk:low|medium|high`

## Minimal command set (bd)

Initialize once per repo:

```bash
bd init
bd status
```

Create feature parent:

```bash
bd create --type feature --title "workflow 01: spec/ac/plan loop" --labels state:new,area:spec
```

Create child tasks:

```bash
bd create --type task --title "spec init + create open_or_init" --labels state:plan,area:spec
bd create --type task --title "spec export deterministic markdown" --labels state:plan,area:spec
```

Link dependency:

```bash
bd link <child-2> <child-1> --relation depends_on
```

Daily execution:

```bash
bd ready
bd show <id>
bd update <id> --status in_progress
```

Finish task:

```bash
bd note <id> "Implemented + verified locally"
bd close <id>
```

## Commit policy (Context/Why/Verify)

Every logical change gets one commit.

Commit template:

```text
<type>: <short title>

Context:
- What area/problem this commit touches.

Why:
- Why this change is needed now.

Verify:
- Commands run and expected result.
```

Recommended types in this repo:

- `feat`, `fix`, `refactor`, `test`, `docs`, `chore`

## Self-review cadence (10-20 commits)

At batch boundary:

1. run local verification pass
2. review commit series end-to-end
3. check open beads and blockers
4. mark batch gate as passed and continue

Suggested commands:

```bash
git log --oneline --decorate -n 30
git diff main...HEAD
bd ready
bd blocked
```

## Local verification profile (no CI yet)

Use one predictable command per level where possible.

- fast checks: lint/unit/smoke
- feature checks: scenario-specific runtime checks
- expensive checks: headed Playwright/noVNC runs only for critical ACs

Until CI exists, every merged slice must have explicit `Verify:` lines in commits.

## Night handoff checklist

Before stopping work:

1. no half-done hidden changes without bead note
2. active bead has a status and next action note
3. last commit includes `Context/Why/Verify`
4. `todo.md` and relevant crate progress files are updated
5. if runtime work was done, keep reproduction command in bead note

Suggested end-of-day commands:

```bash
git status --short
bd ready
bd blocked
bd list --status in_progress
```

## Mapping to current repo artifacts

- High-level scenario checklist: `todo.md`
- Crate progress tracking: `docs/progress/crates/*.md`
- Scenario narrative and execution: `scenarios/greenfield-webapp-url-shortener/notebooks/01-greenfield-webapp-url-shortener.ipynb`

This file defines operating workflow, not product requirements.
