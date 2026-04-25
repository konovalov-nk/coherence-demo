# Monorepo starter for specs + runtime + stacked commits

This archive is a **starter structure** for the monorepo we discussed.

It includes:

- a Rust workspace for the core artifact/runtime/codeintel stack
- a TypeScript `browser-worker` for Playwright-driven browser execution
- docs that describe package boundaries and intended git subtree usage
- subtree helper scripts you can adapt after extraction
- an example `url-shortener` workflow doc to keep the first MVP concrete

## Important note about git subtrees

A `.zip` file cannot preserve actual git subtree history on its own.

So this archive gives you:

- the **directory layout**
- a **subtree manifest**
- helper scripts for `git subtree add/pull/push`
- placeholder package files so each subtree root can later become its own upstream repo

After extracting, initialize a git repo and use the scripts in `scripts/` to wire the subtree remotes.

## High-level shape

- `crates/` — Rust crates (core model, runtimes, review, codeintel)
- `apps/browser-worker/` — TypeScript worker for browser plans and evidence
- `docs/` — architecture notes, subtree strategy, workflow notes
- `examples/` — concrete example artifacts
- `scenarios/` — demo and onboarding scenario packs
- `docker/` — demo environment configurations

## Rust quality workflow (CLI)

Install recommended tooling once:

```bash
make rust-tools-install
```

Run full quality gates locally:

```bash
make rust-ci
```

By default, Rust targets run in quiet mode and mostly show warnings/errors. To see full cargo output:

```bash
make rust-ci QUIET=0
```

To run checks for specific packages only:

```bash
make rust-dev PKGS="spec-core runtime-core"
make rust-ci PKGS="spec-core"
```

Fast dev loop (with auto-format):

```bash
make rust-dev
```

Autofix mode (rustfmt + clippy --fix):

```bash
make rust-dev autofix
# or
make rust-dev AUTOFIX=1
```

Extended pre-release checks:

```bash
make rust-release
```

Available focused targets:

- `make rust-fmt` / `make rust-fmt-check`
- `make rust-check`
- `make rust-clippy`
- `make rust-test`
- `make rust-doc`
- `make rust-deny` / `make rust-audit` / `make rust-machete`
- `make rust-semver` / `make rust-msrv`

Workspace-wide lint policy is configured in `Cargo.toml` under `[workspace.lints.*]` and enabled per crate with:

```toml
[lints]
workspace = true
```

## Demo environment

For interactive scenario walkthroughs, use the lab container:

```bash
# Start the demo environment
make demo-up

# Open http://localhost:8888 in your browser
# Optional live headed browser view: http://localhost:6080/vnc.html
# Demo Rails app: http://localhost:3000

# Stop the demo environment
make demo-down
```

The demo container includes:
- JupyterLab + IRuby kernel
- Ruby on Rails + Node.js + Playwright (Chromium)
- Xvfb + noVNC for headed browser playback
- tmux/terminal tooling for interactive step-by-step runs
- Dagger CLI and Python SDK
- Access to your workspace and Docker daemon

See `docker/README.md` for details.

## Bootstrap docs for agents

Start in `docs/bootstrap/` before asking an agent to implement packages.

For CLI scaffolding conventions, see `docs/cli-conventions.md`.

Recommended reading order:

- `docs/bootstrap/00-vision.md`
- `docs/bootstrap/01-mvp-scope.md`
- `docs/bootstrap/02-architecture.md`
- `docs/bootstrap/03-implementation-order.md`
- `docs/bootstrap/04-url-shortener-workflow.md`
- `docs/bootstrap/05-decision-log.md`

These files are intended to replace a raw chat dump with a smaller, higher-signal bootstrap pack.

## First suggested milestone

Prove one closed loop with:

1. one spec
2. three ACs
3. one browser runtime
4. evidence pack
5. human review surface
6. commit metadata linked to spec + AC ids

Then scale.
