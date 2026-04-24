# ID

PRODUCT-7

# Feature Name

Approve current commit after lint/verify gates

# Specification Level

Product

# Owner

@konovalov-nk

# Status

draft

# Documentation links

- https://git-scm.com/docs/git-status

# Problem / Goal / Intent

Developer needs explicit human-controlled approval after checks pass, so commit
promotion is intentional and traceable.

# Scenarios

## Approve unit after successful lint/verify

Developer marks current unit as approved when gates are green.

## Attempt approval with stale/failed checks

Developer receives blocked state with reason and required next action.

# Artifacts in Scope

- Current unit approval state
- Latest lint status
- Latest verify status
- Approval output/audit signal in local metadata

# Scenario Examples

## Example: approval succeeds after green gates

Preconditions:
- Current unit exists.
- Latest lint and verify status are successful and current.

Action:
- Developer runs approve command.

Postconditions:
- Unit state is marked approved.
- Command outputs approval confirmation and next steps.

# Non-goals

- Automatically approving based on checks without explicit command.
- Re-running lint/verify inside approval command.

# Acceptance Criteria

- AC-1: Approval fails when lint/verify are stale or failing.
- AC-2: Successful approval persists deterministic approved state.
- AC-3: Approval command is idempotent for already approved units.
- AC-4: Output clearly distinguishes approved vs blocked status.

# Traceability

- AC-1 -> `tests/e2e/approve_blocks_on_failed_checks.*` (TODO)
- AC-2 -> `tests/e2e/approve_persists_state.*` (TODO)
- AC-3 -> `tests/e2e/approve_idempotent.*` (TODO)
- AC-4 -> `tests/e2e/approve_output_states.*` (TODO)
