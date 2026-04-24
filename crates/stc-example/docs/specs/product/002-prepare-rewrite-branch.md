# ID

PRODUCT-2

# Feature Name

Prepare rewrite branch for stacked commit operations

# Specification Level

Product

# Owner

@konovalov-nk

# Status

draft

# Documentation links

- https://git-scm.com/docs/git-branch
- https://git-scm.com/docs/git-rebase
- https://git-scm.com/docs/git-cherry-pick

# Problem / Goal / Intent

Developer needs an isolated branch context for history rewrite, so source branch
is safe while stacked operations are prepared and replayed.

# Scenarios

## Prepare rewrite branch from current branch

Developer starts a prepare flow and expects deterministic target branch creation.

## Re-run prepare on existing prepared branch

Developer runs prepare again and expects safe reuse without branch conflicts.

# Artifacts in Scope

- Current base branch reference: `.git/refs/heads/master`
- Current source branch reference
- Target rewrite branch reference
- Stack/base metadata used for replay context

# Scenario Examples

## Example: create rewrite branch from feature branch

Preconditions:
- Current branch is `feature/x`.
- Target rewrite branch does not exist.
- Base reference is resolvable.

Action:
- Developer runs prepare flow.

Postconditions:
- Target rewrite branch is created from intended base/source point.
- Source branch remains unchanged.
- Tool prints target branch and next steps.

# Non-goals

- Automatic conflict resolution of future replay operations.
- Rewriting history on the source branch directly.

# Acceptance Criteria

- AC-1: Prepare never mutates commits on source branch.
- AC-2: Target rewrite branch is created/reused using intended base rules.
- AC-3: Re-running prepare is idempotent and avoids conflicting branch state.
- AC-4: Missing refs/detached HEAD/invalid base return explicit errors.
- AC-5: Success output includes resulting branch and base context.

# Traceability

- AC-1 -> `tests/e2e/prepare_source_unchanged.*` (TODO)
- AC-2 -> `tests/e2e/prepare_creates_target_branch.*` (TODO)
- AC-3 -> `tests/e2e/prepare_idempotent.*` (TODO)
- AC-4 -> `tests/e2e/prepare_invalid_state_errors.*` (TODO)
- AC-5 -> `tests/e2e/prepare_summary_output.*` (TODO)
