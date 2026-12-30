CARGO ?= cargo

.DEFAULT_GOAL := qa
.PHONY: qa ci fmt fmt-check lint test doc check build clean help

## qa: Format check, lint and test
qa: fmt-check lint test

## ci: Everything CI runs, using the versions pinned in Cargo.lock
ci: fmt-check doc
	$(CARGO) clippy --all-targets --all-features --locked -- -D warnings
	$(CARGO) test --all-features --locked

## fmt: Format all code in place
fmt:
	$(CARGO) fmt --all

## fmt-check: Fail if any code is not formatted
fmt-check:
	$(CARGO) fmt --all -- --check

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
