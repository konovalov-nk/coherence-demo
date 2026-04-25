.PHONY: demo-up demo-down demo-logs demo-restart demo-rebuild demo-rebuild-full
.PHONY: rust-tools-install rust-fmt rust-fmt-check rust-check rust-clippy rust-test rust-doc rust-deny rust-audit rust-machete rust-semver rust-msrv rust-dev rust-ci rust-release autofix

QUIET ?= 1
AUTOFIX ?= 0

ifneq ($(filter autofix,$(MAKECMDGOALS)),)
AUTOFIX := 1
endif

ifeq ($(QUIET),1)
CARGO_QUIET := --quiet
else
CARGO_QUIET :=
endif

ifeq ($(AUTOFIX),1)
CLIPPY_FIX_ARGS := --fix --allow-dirty --allow-staged
else
CLIPPY_FIX_ARGS :=
endif

ifneq ($(strip $(PKGS)),)
PACKAGE_SCOPE := $(foreach pkg,$(PKGS),-p $(pkg))
FMT_SCOPE := $(foreach pkg,$(PKGS),-p $(pkg))
else
PACKAGE_SCOPE := --workspace
FMT_SCOPE := --all
endif

demo-up:
	@echo "Starting JupyterLab + Dagger demo container..."
	docker compose -f docker-compose.demo.yml up -d

demo-rebuild:
	@echo "Rebuilding container (incremental)..."
	docker compose -f docker-compose.demo.yml build
	docker compose -f docker-compose.demo.yml up -d

demo-rebuild-full:
	@echo "Rebuilding container (full, no cache)..."
	docker compose -f docker-compose.demo.yml build --no-cache
	docker compose -f docker-compose.demo.yml up -d

demo-down:
	@echo "Stopping demo container..."
	docker compose -f docker-compose.demo.yml down

demo-logs:
	docker compose -f docker-compose.demo.yml logs -f

demo-restart:
	@echo "Restarting demo container..."
	docker compose -f docker-compose.demo.yml restart

.PHONY: help

help:
	@echo "Available commands:"
	@echo "  make demo-up        - Start JupyterLab + Dagger container"
	@echo "  make demo-down      - Stop container"
	@echo "  make demo-logs      - Show container logs"
	@echo "  make demo-restart   - Restart container"
	@echo "  make demo-rebuild   - Rebuild (incremental) and start"
	@echo "  make demo-rebuild-full - Rebuild (full, no cache) and start"
	@echo "  make rust-tools-install - Install recommended Rust quality tools"
	@echo "  make rust-dev       - Fast local dev loop (fmt/check/clippy/test)"
	@echo "  make rust-ci        - Run Rust quality checks pipeline"
	@echo "  make rust-release   - Extended pre-release checks"
	@echo "  make rust-ci PKGS='spec-core runtime-core' - Scope to packages"
	@echo "  make rust-ci QUIET=0 - Show full cargo output"
	@echo "  make rust-dev autofix - Apply clippy/rustfmt autofixes"

rust-tools-install:
	bash scripts/setup-rust-quality-tools.sh

rust-fmt:
	cargo fmt $(CARGO_QUIET) $(FMT_SCOPE)

rust-fmt-check:
	cargo fmt $(CARGO_QUIET) $(FMT_SCOPE) -- --check

rust-check:
	cargo check $(CARGO_QUIET) $(PACKAGE_SCOPE) --all-targets --all-features

rust-clippy:
	cargo clippy $(CARGO_QUIET) $(CLIPPY_FIX_ARGS) $(PACKAGE_SCOPE) --all-targets --all-features

rust-test:
	cargo test $(CARGO_QUIET) $(PACKAGE_SCOPE) --all-features

rust-doc:
	RUSTDOCFLAGS="-D warnings" cargo doc $(CARGO_QUIET) $(PACKAGE_SCOPE) --all-features --no-deps

rust-deny:
	cargo deny check

rust-audit:
	cargo audit

rust-machete:
	cargo machete

rust-semver:
	cargo semver-checks

rust-msrv:
	cargo msrv verify

rust-dev: rust-fmt rust-check rust-clippy rust-test

rust-ci: rust-fmt-check rust-check rust-clippy rust-test

rust-release: rust-ci rust-doc rust-deny rust-audit rust-machete rust-semver rust-msrv

autofix:
	@:
