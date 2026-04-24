# ID

PRODUCT-1

# Feature Name

Scaffold / Initialize stacked-commits repository

# Specification Level

Product

# Owner

@konovalov-nk

# Status

draft

# Documentation links

- https://git-scm.com/docs/git-config
- https://git-scm.com/docs/gitignore

# Problem / Goal / Intent

Developer wants to enable `stc` in an existing Git repository with safe local
defaults, without manual editing of Git config and repo files.

# Scenarios

## Initialize repository for `stc`

Developer runs initialization once and expects repository-local setup.

## Re-run initialization safely

Developer runs initialization again and expects idempotent, non-destructive
behavior.

## Fail with clear guidance

Developer runs command in invalid environment and gets actionable errors.

# Artifacts in Scope

- `.stc-config` (repository-local `stc` configuration file)
- `.gitignore` (repository ignore entries for `stc` build artifacts)
- `git config --local core.commentChar` (repository-local Git comment behavior)

## .stc-config default

```toml
[core]
artifacts_dir = ".stc"
template_rel = "template.json"

cache_rel = "cache"
build_rel = "build"

[git]
comment_char = ";"

# Base branch used as rebase target.
# Detection order:
# 1) `git symbolic-ref --short refs/remotes/origin/HEAD` (strip `origin/`)
# 2) `git show-ref --verify --quiet refs/heads/main`
# 3) `git show-ref --verify --quiet refs/heads/master`
# The first successful check is used as default.
# Otherwise, ask the user to set this explicitly.
default_base_branch = "master"
```

# Scenario Examples

## Example: initialize with defaults in existing Git repo

Preconditions:
- Current directory is a Git repository.
- `.stc-config` does not exist.
- `.gitignore` exists and does not contain `stc` entries.
- `git config --local core.commentChar` is unset.

Action:
- Developer runs `stc init`.

Postconditions:
- `.stc-config` is created with defaults.
- `.gitignore` receives missing `stc` ignore entries only.
- `core.commentChar` is set locally when compatible value is missing.
- CLI prints summary and suggested next step.

# Non-goals

- Modify global Git configuration.
- Infer team workflow beyond provided initialization answers.

# Acceptance Criteria

- AC-1: Running `stc init` in a Git repository creates `.stc-config` when absent.
- AC-2: Initialization presents user default value for `core.commentChar` (`;`).
  Explains why / how to change it as well as how it works.
- AC-3: Initialization updates `.gitignore` additively and never removes unrelated rules.
- AC-4: Initialization sets local `git config --local core.commentChar "<from .stc-config>"`
- AC-5: Re-running `stc init` is idempotent and does not duplicate setup:
        - Ensures rules exist in .gitignore
        - Ensures .stc-config is present and valid
        - Ensures `git config --local core.commentChar` is same as in `.stc-config`
- AC-6: Invalid environments/inputs return actionable, human-readable errors.
        Failure modes:
        - No `git` installed
        - `.gitignore` / `.stc-config` is not readable/writable
- AC-7: Successful run reports changed and unchanged artifacts.

# Traceability

- AC-1 -> `tests/e2e/init/01-creates_config.*` (TODO)
- AC-2 -> `tests/e2e/init/02-presents_default_values.*` (TODO)
- AC-3 -> `tests/e2e/init/03-preserves_gitignore.*` (TODO)
- AC-4 -> `tests/e2e/init/04-sets_comment_char.*` (TODO)
- AC-5 -> `tests/e2e/init/05-idempotent.*` (TODO)
- AC-6 -> `tests/e2e/init/06-invalid_env.*` (TODO)
- AC-7 -> `tests/e2e/init/07-summary_output.*` (TODO)
