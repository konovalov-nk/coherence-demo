# ID

PRODUCT-4

# Feature Name

Build commit message from template

# Specification Level

Product

# Owner

@konovalov-nk

# Status

draft

# Documentation links

- https://git-scm.com/docs/git-commit
- https://git-scm.com/docs/git-config

# Problem / Goal / Intent

Developer needs deterministic commit message assembly from template + section
inputs, with formatting safe for Git commit workflow.

# Scenarios

## Build message from complete inputs

Developer provides title/template/sections and expects normalized output.

## Fail fast on invalid/missing required sections

Developer gets exact errors for missing/invalid required content.

# Artifacts in Scope

- Template JSON describing section order and requirements
- Section content files used as message body inputs
- Output commit message file/stdout stream
- Local Git comment behavior (`core.commentChar`) affecting comment stripping

# Scenario Examples

## Example: build final message from prepared template files

Preconditions:
- Valid template file exists.
- Required section files exist and are non-empty.
- Title input is provided.

Action:
- Developer runs `stc msg build ...`.

Postconditions:
- Output message preserves template order.
- Title/body formatting is normalized.
- Missing/invalid required data would have failed with actionable error.

# Non-goals

- Run policy lint checks beyond build-time structural validation.
- Create Git commit object directly.

# Acceptance Criteria

- AC-1: Missing required section causes non-zero exit and actionable error.
- AC-2: Built message preserves section order from template contract.
- AC-3: Output formatting enforces title/body normalization rules.
- AC-4: Comment stripping follows configured/local Git comment behavior.
- AC-5: Command writes final message to requested output target.

# Traceability

- AC-1 -> `tests/e2e/build_missing_required_section.*` (TODO)
- AC-2 -> `tests/e2e/build_preserves_section_order.*` (TODO)
- AC-3 -> `tests/e2e/build_normalizes_formatting.*` (TODO)
- AC-4 -> `tests/e2e/build_comment_char_behavior.*` (TODO)
- AC-5 -> `tests/e2e/build_writes_output_target.*` (TODO)
