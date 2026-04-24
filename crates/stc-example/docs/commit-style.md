# Commit style

We treat commit history as decision documentation.

## Rules

- Title is one line, imperative mood, target max 50 characters.
- Keep one blank line between title and body.
- Wrap body near 72 characters.
- `# Verify` is required and must be explicit.
  - Add concrete commands when verification exists.
  - If verification is not needed, add a reason (for example typo-only).
- Use `stc msg template --dir .stc/message --template-file .stc/template.json`.
- Section files are parsed with `core.commentChar` from git config.
  - If your headings in commit message use `#`, set `core.commentChar` to `;`.
  - Otherwise git can strip `# Context`/`# Why` lines on commit.
- Use sections in this exact order:
  - `# Context`
  - `# Why`
  - `# Verify`
  - `# Refs`

## Template

```text
<type(scope): concise title>

# Context
What state the system is in and what changed.

# Why
Why this approach was chosen.

# Verify
- cargo test
- cargo run -- --help

# Verify (alternative when checks are not needed)
- not required: typo-only change, no behavior impact

# Refs
- git:<sha> or URL or ticket
- https://br11k.prose.sh/2026-03-23-code-review-bottleneck-part-1-stacked-commits
```

## What to write (short guide)

- `Context`: current state, concrete problem, constraints/invariants, key references.
- `Why`: why this option, tradeoffs, and why it should solve the problem.
- `Verify`: executable checks, or explicit `not required: <reason>`.
- `Refs`: links to prior commits/specs/issues; do not replace Context/Why with ticket ID only.
