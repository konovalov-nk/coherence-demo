# ID

PRODUCT-6

# Feature Name

Verify current commit using verify engine

# Specification Level

Product

# Owner

@konovalov-nk

# Status

draft

# Documentation links

- https://git-scm.com/docs/git-diff

# Problem / Goal / Intent

Developer needs a verification gate for commit/unit correctness beyond message
lint, before explicit approval.

# Scenarios

## Run verify in local development flow

Developer executes verify and gets pass/fail with actionable context.

## Run verify in strict automation mode

CI/agent executes strict mode and expects deterministic behavior.

# Artifacts in Scope

- Verification inputs (current unit/commit context)
- Verify engine outputs (human and JSON)
- Strict mode behavior used by automation gates

# Scenario Examples

## Example: verify fails due to policy violation

Preconditions:
- Current unit exists.
- Verify engine detects a violation.

Action:
- Developer runs `stc verify --strict`.

Postconditions:
- Command returns non-zero.
- Output includes failing checks and remediation hints.
- Approval gate remains blocked.

# Non-goals

- Message formatting policy checks (handled by lint).
- Automatic remediation of detected failures.

# Acceptance Criteria

- AC-1: Verification failures block progression to approval stage.
- AC-2: Failure output includes explicit failing checks and remediation guidance.
- AC-3: Strict mode is deterministic and stable for CI usage.
- AC-4: JSON output is machine-consumable for automation pipelines.

# Traceability

- AC-1 -> `tests/e2e/verify_blocks_approval.*` (TODO)
- AC-2 -> `tests/e2e/verify_failure_diagnostics.*` (TODO)
- AC-3 -> `tests/e2e/verify_strict_deterministic.*` (TODO)
- AC-4 -> `tests/e2e/verify_json_output_schema.*` (TODO)
