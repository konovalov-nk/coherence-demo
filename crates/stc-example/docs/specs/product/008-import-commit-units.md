# ID

PRODUCT-8

# Feature Name

Import existing commits into stacked units

# Specification Level

Product

# Owner

@konovalov-nk

# Status

draft

# Documentation links

- https://git-scm.com/docs/git-log

# Problem / Goal / Intent

Developer wants to bootstrap stack metadata from existing history so old commits
can enter the same structured workflow as newly created units.

# Scenarios

## Import from current branch range

Developer imports selected history and expects ordered units.

## Continue work after partial import failures

Developer receives actionable diagnostics for unresolved imported content.

# Artifacts in Scope

- Source branch/range commit list
- Per-unit metadata files
- Per-unit section placeholder files
- Import diagnostics output

# Scenario Examples

## Example: import three commits from current branch

Preconditions:
- Source range resolves to three commits.
- Target stack metadata does not yet include these commits.

Action:
- Developer runs `stc import --from ... --to ...`.

Postconditions:
- Three units are created in deterministic order.
- Each unit has metadata + section placeholders.
- Command reports imported count and unresolved TODO fields.

# Non-goals

- Rewriting imported commit content immediately.
- Auto-approving imported units.

# Acceptance Criteria

- AC-1: Imported units preserve deterministic ordering from source history.
- AC-2: Each imported unit contains required metadata and section placeholders.
- AC-3: Partial failures provide explicit diagnostics and recovery guidance.
- AC-4: Import summary reports imported/skipped/failed units.

# Traceability

- AC-1 -> `tests/e2e/import_preserves_order.*` (TODO)
- AC-2 -> `tests/e2e/import_creates_unit_metadata.*` (TODO)
- AC-3 -> `tests/e2e/import_partial_failure_diagnostics.*` (TODO)
- AC-4 -> `tests/e2e/import_summary_counts.*` (TODO)
