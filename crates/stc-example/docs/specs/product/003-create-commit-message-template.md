# ID

PRODUCT-3

# Feature Name

Create commit message template

# Specification Level

Product

# Owner

@konovalov-nk

# Status

draft

# Documentation links

- https://git-scm.com/docs/git-commit

# Problem / Goal / Intent

Developer needs reusable message structure and default section files so commit
quality is consistent across manual and automated flows.

# Scenarios

## Create template with defaults

Developer runs template command and expects complete starter files.

## Run command when files already exist

Developer expects safe behavior and no accidental overwrite.

# Artifacts in Scope

- Template config file (JSON template contract)
- Section markdown files (`context`, `why`, `verify`, `refs`)
- Optional output directory for template artifacts

# Scenario Examples

## Example: generate new template in empty `.stc/`

Preconditions:
- Target template file does not exist.
- Target sections directory exists or can be created.

Action:
- Developer runs `stc msg template`.

Postconditions:
- Template file is created.
- Default section files are created and mapped by template.
- CLI prints paths and build command hint.

# Non-goals

- Auto-fill section content with project-specific text.
- Validate final commit message against policy (handled by lint/build flow).

# Acceptance Criteria

- AC-1: Command creates template config in selected/default location.
- AC-2: Command creates default section files referenced by template.
- AC-3: Existing files are not overwritten without explicit overwrite signal.
- AC-4: Output includes file paths and next-step usage hint.

# Traceability

- AC-1 -> `tests/e2e/template_creates_config.*` (TODO)
- AC-2 -> `tests/e2e/template_creates_sections.*` (TODO)
- AC-3 -> `tests/e2e/template_no_overwrite_without_flag.*` (TODO)
- AC-4 -> `tests/e2e/template_output_next_step.*` (TODO)
