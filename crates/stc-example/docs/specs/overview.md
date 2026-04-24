# Product

Current phase tracks only **Product** level specs. Technical and Infrastructure
levels will be added later.

- Init (set up repository for `stc` workflow, defaults, repo config)
  - Spec: `docs/specs/product/001-scaffold-init.md`
- Prepare (create isolated branch from current branch to rewrite/apply history)
  - Spec: `docs/specs/product/002-prepare-rewrite-branch.md`
- Create commit message template (create/store reusable template and section files)
  - Spec: `docs/specs/product/003-create-commit-message-template.md`
- Build commit from template (assemble commit message from template and inputs)
  - Spec: `docs/specs/product/004-build-commit-from-template.md`
- Lint current commit using linter engine (built-in/custom)
  - Spec: `docs/specs/product/005-lint-current-commit.md`
- Verify using verify engine (built-in/custom)
  - Spec: `docs/specs/product/006-verify-current-commit.md`
- Approve current commit (explicit gate after lint/verify pass)
  - Spec: `docs/specs/product/007-approve-current-commit.md`

## Additional Draft Specs (Roadmap Coverage)

- Import existing commits into stack metadata
  - Spec: `docs/specs/product/008-import-commit-units.md`
- List stack commit units and completion state
  - Spec: `docs/specs/product/009-list-commit-units.md`
- Apply stack and replay commits
  - Spec: `docs/specs/product/010-apply-stack.md`
- Distribution and release automation
  - Spec: `docs/specs/product/011-distribution-release.md`
- Installation, shell completion, and local docs
  - Spec: `docs/specs/product/012-installation-and-shell-integration.md`
