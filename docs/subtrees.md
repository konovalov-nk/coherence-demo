# Git subtree strategy

This repo is designed so each crate/app path can later be connected to a dedicated upstream repo via `git subtree`.

## Why subtree here?

- keep one working monorepo for agent context
- preserve ability to split/publish pieces independently
- avoid making the initial workflow depend on a multi-repo setup

## Typical commands

Add a subtree:

```bash
git remote add runtime-core-upstream git@github.com:your-org/runtime-core.git
git subtree add --prefix=crates/runtime-core runtime-core-upstream main --squash
```

Pull updates from a subtree upstream:

```bash
git subtree pull --prefix=crates/runtime-core runtime-core-upstream main --squash
```

Push local subtree changes upstream:

```bash
git subtree push --prefix=crates/runtime-core runtime-core-upstream main
```

## Suggested rule

Do **not** make every tiny crate its own public repo on day 1.

Good early split boundaries:

- `stc-*`
- `spec-*`
- `runtime-*`
- `review-*`
- `codeintel-*`
- `apps/browser-worker`

You can still keep finer-grained internal crates inside the monorepo.
