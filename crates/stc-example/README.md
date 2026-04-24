# stacked-commits

`stacked-commits` is a CLI for human and AI agents to turn mixed changes into
small, reviewable commits with explicit `Context` and `Why` sections.

Current status: CLI scaffold is in place, and `msg build` supports file-based templates.

## Background

- Original write-up: https://blog.br11k.dev/2026-03-23-code-review-bottleneck-part-1-stacked-commits

## Binary

The installed binary is `stc`.

```bash
cargo run -- --help
```

## Commands (scaffold)

```bash
stc init --base main --ticket TICKET-123
stc msg template --dir .stc/message --template-file .stc/template.json
stc msg build \
  --title "feat(cli): scaffold command tree" \
  --template-file .stc/template.json \
  --sections-dir .stc/message \
  --output-file /tmp/commit.msg
stc msg lint --file .git/COMMIT_EDITMSG
stc verify --strict
stc --json verify
```

`stc msg template` creates:
- one template config file (`.stc/template.json` by default),
- section files on disk (`.stc/message/*.md`) for human/agent review.

Comment behavior follows git's `core.commentChar`:

```bash
git config --get core.commentChar
# recommended for markdown headings in commit body:
git config core.commentChar ';'
```

When `core.commentChar` is `#`, git may strip `# Context` / `# Why` headings
during commit cleanup. `stc msg build` warns about this.

## Goals

- Keep commit history useful for future engineers and AI agents.
- Capture minimal viable context without duplicating knowledge.
- Support stacked commit workflows and deterministic automation.

## Planning

- Roadmap: `docs/roadmap.md`

## Development

```bash
cargo fmt
cargo test
```

## License

MIT. See `LICENSE`.
