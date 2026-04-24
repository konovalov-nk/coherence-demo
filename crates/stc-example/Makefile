.PHONY: help fmt test check clippy run template clean

help:
	@printf "Targets:\n"
	@printf "  make fmt      - run rustfmt\n"
	@printf "  make test     - run tests\n"
	@printf "  make check    - run cargo check\n"
	@printf "  make clippy   - run clippy with warnings as errors\n"
	@printf "  make run      - run stc --help\n"
	@printf "  make template - generate default message template\n"
	@printf "  make template-force - generate default message template and overwrite existing files\n"
	@printf "  make clean    - clean build artifacts\n"

fmt:
	cargo fmt

test:
	cargo test

check:
	cargo check

clippy:
	cargo clippy -- -D warnings

run:
	cargo run -- --help

template:
	cargo run -- msg template --dir .stc/message --template-file .stc/template.json

template-force:
	cargo run -- msg template --dir .stc/message --template-file .stc/template.json --force

clean:
	cargo clean
