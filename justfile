# Task runner. Three levels of checks, each one longer and run less often than the one before:
# `just check` before every commit, `just gate` at the end of a phase, `just release` before a release.
set shell := ["bash", "-euo", "pipefail", "-c"]

# A `just` that a recipe starts prints the time of each recipe that it runs
export JUST_TIME := "true"

# List recipes
default:
    @just --list

# Before every commit. Groups that do not share a build folder run at the same time.
[parallel]
check: fmt-check rust-checks scripts-lint docs-lint

# These share a build folder, so they take turns
[private]
rust-checks: lint no-template-crate test

# At the end of a phase: `check`, and the checks that take minutes. Each step prints its time
gate:
    just check coverage doc-test msrv deny doc-build speed
    just features --ends

# Before a release only: `gate`, and the checks that take longest
release: gate
    just features

# Build and test with no feature, each one, and all of them. `--ends` takes only the first and the last
features *OPTIONS:
    node scripts/features.mjs {{OPTIONS}}

# Add a working sample, with a test: `just new tool NAME`, `just new event NAME`, or `just new feature NAME`
new KIND NAME:
    node scripts/new.mjs {{quote(KIND)}} {{quote(NAME)}}

# In a project, each line below names its crates with `-p`. `just new feature` adds its crate to them. Add a
# crate that you make by hand to each line too, or no check builds it, and its tests never run.

# Runs every test. The examples in the documentation take long to build, so `gate` runs them, as `doc-test`
test:
    cargo test -p rules-management -p rules-management-custom -p rules-management-engine -p rules-management-mounts -p mcpref-content -p mcpref-content-oci -p mcpref-core -p mcpref-input -p mcpref-resources -p mcpref-stdio -p mcpref-testkit -p mcpref-tools --all-features --lib --bins --tests

# Run one test by name
test-single NAME:
    cargo test -p rules-management -p rules-management-custom -p rules-management-engine -p rules-management-mounts -p mcpref-content -p mcpref-content-oci -p mcpref-core -p mcpref-input -p mcpref-resources -p mcpref-stdio -p mcpref-testkit -p mcpref-tools --all-features {{NAME}}

# Runs every test, and fails under 90% line coverage. Needs cargo-llvm-cov
coverage:
    cargo llvm-cov -p rules-management -p rules-management-custom -p rules-management-engine -p rules-management-mounts -p mcpref-content -p mcpref-content-oci -p mcpref-core -p mcpref-input -p mcpref-resources -p mcpref-stdio -p mcpref-testkit -p mcpref-tools --all-features --fail-under-lines 90

# Only the examples in the documentation. `test` and `coverage` leave them out
doc-test:
    cargo test -p rules-management -p rules-management-custom -p rules-management-engine -p rules-management-mounts -p mcpref-content -p mcpref-content-oci -p mcpref-core -p mcpref-input -p mcpref-resources -p mcpref-stdio -p mcpref-testkit -p mcpref-tools --all-features --doc

fmt:
    cargo fmt -p rules-management -p rules-management-custom -p rules-management-engine -p rules-management-mounts

fmt-check:
    cargo fmt -p rules-management -p rules-management-custom -p rules-management-engine -p rules-management-mounts -- --check

lint:
    cargo clippy -p rules-management -p rules-management-custom -p rules-management-engine -p rules-management-mounts -p mcpref-content -p mcpref-content-oci -p mcpref-core -p mcpref-input -p mcpref-resources -p mcpref-stdio -p mcpref-testkit -p mcpref-tools --all-targets --all-features -- -D warnings

doc-build:
    RUSTDOCFLAGS="-D warnings" cargo doc -p rules-management -p rules-management-custom -p rules-management-engine -p rules-management-mounts -p mcpref-content -p mcpref-content-oci -p mcpref-core -p mcpref-input -p mcpref-resources -p mcpref-stdio -p mcpref-testkit -p mcpref-tools --no-deps --all-features

# 1,000 documents in less than one second
speed:
    cargo test --release -p rules-management --test commands -- --ignored --exact commands::a_thousand_documents_take_less_than_a_second

# Print the tests that show each requirement, with their results
evidence:
    node scripts/evidence.mjs

# The engine depends on no crate of the template (ADR-005)
no-template-crate:
    tree="$(cargo tree -p rules-management-engine --prefix none)"; ! grep -E '^(mcpref|rmcp)' <<<"$tree"

deny:
    cargo deny check

# Build on the minimum supported Rust version
msrv:
    cargo +1.95 check -p rules-management -p rules-management-custom -p rules-management-engine -p rules-management-mounts -p mcpref-content -p mcpref-content-oci -p mcpref-core -p mcpref-input -p mcpref-resources -p mcpref-stdio -p mcpref-testkit -p mcpref-tools --all-features --target-dir "$(scripts/build-folder.sh)/msrv"

# Workflows, action pins, the Git hooks, and shell scripts
scripts-lint:
    actionlint
    scripts/check-pins.sh
    scripts/check-hooks.sh
    git ls-files -z --cached --others --exclude-standard '*.sh' '.githooks/*' | xargs -0 shellcheck

# The form of every Markdown page, and the crates of the template. The research notes are kept as they were written
docs-lint:
    npx --yes markdownlint-cli2@0.25.0 '**/*.md' '#target' '#node_modules' '#site' '#research_notes' '#reports'
    # Each crate of the template is as the record says. The template itself has no record
    node scripts/check-template-crates.mjs

# The documentation site, with the demonstration as a capture, built and with its links checked. Not in check
site:
    cargo build --quiet --locked -p rules-management
    node demo/demonstration.mjs "$(cargo metadata --format-version 1 --no-deps | node -p 'JSON.parse(require("fs").readFileSync(0)).target_directory')/debug/rules-management" site/src/content/docs/demonstration.md
    npm ci --prefix site --no-audit --no-fund
    npm run build --prefix site
    npm run check-links --prefix site

# Run `check` from Git at each commit and merge: once per clone
hooks:
    git config core.hooksPath .githooks
