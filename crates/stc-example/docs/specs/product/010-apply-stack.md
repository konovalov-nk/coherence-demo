# ID

PRODUCT-10

# Feature Name

Apply stack and replay commit units

# Specification Level

Product

# Owner

@konovalov-nk

# Status

draft

# Documentation links

- https://git-scm.com/docs/git-cherry-pick
- https://git-scm.com/docs/git-rebase

# Problem / Goal / Intent

Developer needs deterministic replay of prepared units to target branch with
rebuilt commit messages and clear failure boundaries.

# Scenarios

## Apply full stack to target branch

Developer applies all ready units and expects deterministic commit sequence.

## Stop safely on first blocking failure

Developer receives context for failing unit and can recover intentionally.

# Artifacts in Scope

- Prepared unit metadata/order
- Target branch commit history
- Rebuilt commit messages
- Apply execution summary and failure diagnostics

# Scenario Examples

## Example: apply three ready units

Preconditions:
- Three units are ready and ordered.
- Target branch exists and is checked out/selected.

Action:
- Developer runs `stc apply`.

Postconditions:
- Units are replayed in metadata order.
- Rebuilt messages are used for resulting commits.
- Summary reports applied count and resulting branch state.

# Non-goals

- Automatic resolution of merge/rebase conflicts.
- Silent continuation after blocking failure.

# Acceptance Criteria

- AC-1: Replay order matches deterministic unit metadata order.
- AC-2: Generated commits use rebuilt message content from template flow.
- AC-3: Blocking failure reports failing unit context and reason.
- AC-4: Branch state after failure remains understandable for recovery.

# Traceability

- AC-1 -> `tests/e2e/apply_preserves_unit_order.*` (TODO)
- AC-2 -> `tests/e2e/apply_uses_rebuilt_messages.*` (TODO)
- AC-3 -> `tests/e2e/apply_failure_unit_context.*` (TODO)
- AC-4 -> `tests/e2e/apply_failure_recoverable_state.*` (TODO)
