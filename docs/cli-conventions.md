# CLI conventions (MVP)

This repo uses a lightweight convention-over-configuration pattern for Rust CLIs.

Shared reusable pieces live in `crates/cli-core` and are imported by concrete CLI crates (`stc-cli`, future tools).

## Command shape

- Primary shape: `tool <command> [flags]`
- Keep command names as verbs: `init`, `check`, `doctor`, `export`, `list`, `show`, `create`, `update`, `link`
- Keep flag names long-form and explicit (`--format`, `--config`, `--deny-warnings`)

## Global flags

Default globals for new CLI crates:

- `--verbose` (counted: repeatable)
- `--quiet`
- `--format text|json`
- `--config <path>`

## Layering rule

- `clap` types (`Parser`, `Args`, `Subcommand`) stay at the CLI boundary
- Command handlers convert args into domain input types
- Domain logic does not depend on `clap`

## Module structure

Suggested layout:

```text
src/
  main.rs          # parse + dispatch only
  cli.rs           # clap declarations
  (from cli-core)  # CliContext + CommandRouter + output emitters
  commands/
    mod.rs
    init.rs
    check.rs
    doctor.rs
```

## Output convention

- Human mode: concise text
- Machine mode: stable JSON object
- Prefer one `--format` switch over ad-hoc `--json`/`--machine` flags

## Error mapping policy

Use `cli-core` shared mapping (`CliError` + `finalize`) for deterministic exits.

Exit code mapping:

- `1` internal
- `2` usage
- `3` config
- `4` validation
- `5` not_found

Rules:

- Return user-safe messages by default
- Show extra internal details only with `--verbose`
- Keep JSON error shape deterministic (`code`, `kind`, `message`, optional `details`)

## Logging policy

Use `cli-core::init_logging` in `main` before command dispatch.

Defaults:

- sink: `stderr`
- format: compact text
- level by verbosity: `info` (default), `debug` (`-v`), `trace` (`-vv`)
- quiet mode (`--quiet`) raises default threshold to `warn`
- `RUST_LOG` overrides defaults via `EnvFilter`

## Shared vs per-CLI boundaries

Use this split to keep CLIs consistent without over-abstracting domain behavior.

Shared in `cli-core`:

- `CliContext` and common global runtime shape
- command routing contract (`CommandRouter`)
- output rendering primitives (`text`/`json`)
- error mapping and stable exit codes (`CliError`, `finalize`)
- logging initialization (`init_logging`)

Per-CLI crate (`stc-cli`, `runtime-cli`, ...):

- concrete command tree and command names
- clap arg structs and command-specific flag semantics
- domain orchestration and application use-cases
- command result payload schemas owned by that tool
- integration with tool-specific storage/services

Must stay per-CLI (do not move to shared):

- domain-specific validation rules
- user-facing wording tightly tied to one product flow
- adapters that pull in heavy/optional dependencies not needed by all CLIs

Promotion rule (per-CLI -> shared):

- used by at least two CLI crates
- no domain nouns from a single tool in the API
- stable and generic enough to avoid breaking churn
- has at least one usage example in another CLI before extraction
