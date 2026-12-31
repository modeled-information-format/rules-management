# rules-management task runner. `just check` is the full local gate.
set shell := ["bash", "-euo", "pipefail", "-c"]

# List recipes
default:
    @just --list

# The full gate. Groups that do not share a build folder run at the same time
[parallel]
check: fmt-check rust-checks coverage msrv deny docs-lint

# These share a build folder, so they take turns
[private]
rust-checks: lint doc-build no-template-crate

# Everything, with the slow checks that are not in `check`
gate: check speed

# 1,000 documents in less than one second
speed:
    cargo test --release -p rules-management-cli --test commands -- --ignored --exact commands::a_thousand_documents_take_less_than_a_second

test:
    cargo test --workspace --all-features

# Run one test by name
test-single NAME:
    cargo test --workspace --all-features {{NAME}}

# Runs every test, and fails under 90% line coverage. Needs cargo-llvm-cov
coverage:
    cargo llvm-cov --workspace --all-features --fail-under-lines 90

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

lint:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

doc-build:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features

# The engine depends on no crate of the template (ADR-005)
no-template-crate:
    tree="$(cargo tree --workspace --prefix none)"; ! grep -E '^(mcpref|rmcp)' <<<"$tree"

deny:
    cargo deny check

# Build on the minimum supported Rust version
msrv:
    cargo +1.95 check --workspace --all-features --target-dir "${CARGO_TARGET_DIR:-target}/msrv"

# The form of every Markdown page. The research notes are kept as they were written
docs-lint:
    npx --yes markdownlint-cli2@0.25.0 '**/*.md' '#target' '#node_modules' '#research_notes' '#reports'
