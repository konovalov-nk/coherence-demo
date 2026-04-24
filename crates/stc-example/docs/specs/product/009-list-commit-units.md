# ID

PRODUCT-9

# Feature Name

List commit units and completion status

# Specification Level

Product

# Owner

@konovalov-nk

# Status

draft

# Documentation links

- https://git-scm.com/docs/git-status

# Problem / Goal / Intent

Developer/automation needs a deterministic view of unit states to decide what to
edit, verify, approve, or apply next.

# Scenarios

## List units in human-readable mode

Developer inspects unit readiness and blocking states.

## List units in JSON mode for orchestration

Agent/CI consumes machine-readable state to drive workflow.

# Artifacts in Scope

- Unit metadata state files
- Derived readiness/completion status
- Human and JSON output formats

# Scenario Examples

## Example: list three units with mixed status

Preconditions:
- Three units exist with different stage states.

Action:
- Developer runs `stc unit list --json`.

Postconditions:
- Output returns ordered units.
- Each unit includes stable identifier and state fields.
- Missing/corrupted metadata would return explicit error.

# Non-goals

- Mutating unit state during list operation.
- Running lint/verify checks implicitly.

# Acceptance Criteria

- AC-1: Output includes stable unit identifiers and stage status.
- AC-2: JSON output is deterministic and parse-friendly.
- AC-3: Missing/corrupted metadata returns explicit error and non-zero exit.
- AC-4: Human-readable mode highlights blocked vs ready units clearly.

# Traceability

- AC-1 -> `tests/e2e/unit_list_identifiers_and_state.*` (TODO)
- AC-2 -> `tests/e2e/unit_list_json_stable.*` (TODO)
- AC-3 -> `tests/e2e/unit_list_corrupt_metadata_error.*` (TODO)
- AC-4 -> `tests/e2e/unit_list_human_readable_states.*` (TODO)
