CARGO ?= cargo
# Nightly used only for rustfmt (wrap_comments is unstable). Keep in sync with
# the fmt job in .github/workflows/checks.yml.
FMT_TOOLCHAIN ?= nightly-2026-12-01

.DEFAULT_GOAL := qa
.PHONY: qa ci ci-lint ci-test ci-doc fmt fmt-check lint test doc check build clean help

## qa: Format check, lint and test
qa: fmt-check lint test

## ci: Everything CI runs, using the versions pinned in Cargo.lock
ci: fmt-check ci-doc ci-lint ci-test

## ci-lint: Clippy on all targets and features with Cargo.lock enforced
ci-lint:
	$(CARGO) clippy --all-targets --all-features --locked -- -D warnings

## ci-test: Tests with all features and Cargo.lock enforced
ci-test:
	$(CARGO) test --all-features --locked

## ci-doc: Docs with all features and Cargo.lock enforced, warnings as errors
ci-doc:
	RUSTDOCFLAGS="-D warnings" $(CARGO) doc --no-deps --all-features --locked

## fmt: Format all code in place
fmt:
	$(CARGO) +$(FMT_TOOLCHAIN) fmt --all

## fmt-check: Fail if any code is not formatted
fmt-check:
	$(CARGO) +$(FMT_TOOLCHAIN) fmt --all -- --check

## lint: Run clippy on all targets, treating warnings as errors
lint:
	$(CARGO) lint

## test: Run all tests
test:
	$(CARGO) test

## doc: Build docs, treating rustdoc warnings as errors
doc:
	RUSTDOCFLAGS="-D warnings" $(CARGO) doc --no-deps --all-features

## check: type-check of all targets
check:
	$(CARGO) check --all-targets

## build: Build the project
build:
	$(CARGO) build

## clean: Remove build artifacts
clean:
	$(CARGO) clean

## help: List targets
help:
	@grep -E '^## ' $(MAKEFILE_LIST) | sed 's/^## /  /'
