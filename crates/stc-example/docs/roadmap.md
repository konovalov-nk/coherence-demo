# Roadmap

This roadmap is intentionally small and execution-focused.

## Product Flow (high-level)

- [ ] Init
  - Spec: `docs/specs/product/scaffold-init.md` (draft)
- [ ] Prepare
  - Spec: `docs/specs/product/prepare-rewrite-branch.md` (draft)
- [ ] Create commit message template
  - Spec: `docs/specs/product/create-commit-message-template.md` (draft)
- [ ] Build commit from template
  - Spec: `docs/specs/product/build-commit-from-template.md` (draft)
- [ ] Lint current commit
  - Spec: `docs/specs/product/lint-current-commit.md` (draft)
- [ ] Verify current commit
  - Spec: `docs/specs/product/verify-current-commit.md` (draft)
- [ ] Approve current commit
  - Spec: `docs/specs/product/approve-current-commit.md` (draft)

## v0.1 (current baseline)

- [x] Bootstrap Rust crate and `stc` binary.
- [x] Define commit message contract (`Context`, `Why`, `Verify`, `Refs`).
- [x] Scaffold CLI command tree (`init`, `msg`, `verify`) with `--json` mode.

## v0.2 (dogfooding essentials)

- [ ] `stc msg build`
  - Spec: `docs/specs/product/build-commit-from-template.md` (draft)
  - Build commit message from `--title`, `--template-file`, `--sections-dir`.
  - Parse sections declared in template JSON (`heading`, `file`, `required`).
  - Respect `core.commentChar` when stripping comments from section files.
  - Enforce blank line after title.
  - Wrap body around 72 chars.
- [x] `stc msg template`
  - Spec: `docs/specs/product/create-commit-message-template.md` (draft)
  - Generate default on-disk section files (`context`, `why`, `verify`, `refs`).
  - Generate a default JSON template file describing section order and mapping.
- [ ] `stc msg lint`
  - Spec: `docs/specs/product/lint-current-commit.md` (draft)
  - Validate required sections and non-empty content.
  - Validate title length target (<= 50 chars).
  - Provide machine-readable lint errors in JSON mode.
- [ ] Add tests for builder/linter edge cases.

## v0.3 (stack metadata)

- [ ] `stc init`
  - Spec: `docs/specs/product/scaffold-init.md` (draft)
  - Create `.git/stacked-commits/<stack-id>/meta.json`.
  - Capture base branch, base commit, ticket, version.
- [ ] `stc import`
  - Spec: `docs/specs/product/import-commit-units.md` (draft)
  - Import commit units from current branch/range.
  - Create per-unit folders with `context.md`, `why.md`, `unit.json`.
- [ ] `stc unit list --json`
  - Spec: `docs/specs/product/list-commit-units.md` (draft)
  - Show unit completion status for human/AI orchestration.

## v0.4 (apply and verify)

- [ ] `stc apply`
  - Spec: `docs/specs/product/apply-stack.md` (draft)
  - Replay units to `stacked-commits/<source>/vN` branch.
  - Write rebuilt commit messages.
- [ ] `stc verify`
  - Spec: `docs/specs/product/verify-current-commit.md` (draft)
  - Compare original and rebuilt trees from base.
  - Detect policy violations (missing refs, broken links, invalid structure).

## v0.5 (distribution)

- [ ] Release automation (`cargo-dist` or equivalent).
  - Spec: `docs/specs/product/distribution-release.md` (draft)
- [ ] Install paths: `cargo install`, GitHub Releases, Homebrew tap.
  - Spec: `docs/specs/product/installation-and-shell-integration.md` (draft)
- [ ] Shell completions and concise man page.
  - Spec: `docs/specs/product/installation-and-shell-integration.md` (draft)

## Non-goals for now

- Full interactive TUI.
- Deep Git internals abstraction before workflow is stable.
- Automatic commit splitting without explicit human-approved units.
