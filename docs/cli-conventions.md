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
