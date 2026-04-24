# ID

PRODUCT-5

# Feature Name

Lint current commit message using linter engine

# Specification Level

Product

# Owner

@konovalov-nk

# Status

draft

# Documentation links

- https://git-scm.com/docs/git-commit

# Problem / Goal / Intent

Developer needs a fast quality gate for commit message policy before approval or
publish steps.

# Scenarios

## Lint commit message in local workflow

Developer runs lint and expects immediate pass/fail feedback.

## Consume diagnostics in automation

Developer/agent uses JSON output for deterministic machine handling.

# Artifacts in Scope

- Commit message input file (or equivalent message source)
- Lint rule set for required sections/title policy
- Human and JSON diagnostics output

# Scenario Examples

## Example: lint fails due to missing required section

Preconditions:
- Commit message file exists.
- Required section is missing/empty.

Action:
- Developer runs `stc msg lint --file ...`.

Postconditions:
- Command returns non-zero.
- Diagnostics identify failing rule/section.
- JSON mode returns machine-readable error structure.

# Non-goals

- Build or mutate commit message content.
- Verify code/tree-level correctness (handled by verify stage).

# Acceptance Criteria

- AC-1: Policy failures produce non-zero exit.
- AC-2: Diagnostics identify exact failing rule/section.
- AC-3: JSON diagnostics are stable for automation consumption.
- AC-4: Valid messages return success without false positives.

# Traceability

- AC-1 -> `tests/e2e/lint_nonzero_on_failure.*` (TODO)
- AC-2 -> `tests/e2e/lint_reports_rule_details.*` (TODO)
- AC-3 -> `tests/e2e/lint_json_diagnostics_schema.*` (TODO)
- AC-4 -> `tests/e2e/lint_success_path.*` (TODO)
