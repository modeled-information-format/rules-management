# AGENTS.md

Guidance for coding agents in this repository.

## What this is

A Model Context Protocol (MCP) server in Rust. Read `README.md`, then `docs/README.md`.

## Layout

| Path | Holds |
|---|---|
| `crates/` | One crate for each feature. A crate whose name starts like `mcpref-core` is the template's. `crates/rules-management` is the program: it holds the name, the features, and the commands. `crates/rules-management-engine` has the rules engine, and depends on no crate of the template. `crates/rules-management-mounts` reads the organization layers from OCI artifacts. `crates/rules-management-custom` has the resource and the tools |
| `docs/` | How-to and reference pages |
| `site/` | The documentation site, Astro and Starlight. Its pages are `docs/`, linked and not copied |
| `demo/` | The script that captures the demonstration for the site |
| `scripts/` | What the task runner and the workflows run |

## Rules

- **Check the source first.** Confirm a claim about MCP in the 2026-07-28 specification, and a claim
  about `rmcp` in the source of the pinned version, before you build on it.
- **A safety rule needs a test that fails without it.** Watch it fail first.
- **Keep the core closed.** A new feature does not edit `mcpref-core` or another feature's crate. Start
  with `just new feature NAME`.
- **Leave the template's crates as they are.** A crate whose name starts like `mcpref-core` came from the template,
  also when this project does not use it. Do not edit, rename, or remove one. Put this project's code in the
  crates that have the project's name. `template.toml` records each of these crates, and `just check` fails
  when one differs from it. Do not edit the record.
- **Take a newer version of the template with the skill `update-template`.** It works on a branch, and runs
  `scripts/update-template.mjs`, which replaces the template's crates and nothing else.
- **Log no private text.** No arguments, content, or credentials, at any level.
- **No credentials** in the repository, configuration, fixtures, or output.

## Gates

There are three levels. The longest runs least often, last, and only on code that passed the levels below. Report
the real result and the level.

| Command | Use | Holds | Limit |
|---|---|---|---|
| `just check` | Before every commit, and after each batch of fixes | The format, the lints, the tests without the examples in the documentation, and the form of the pages and the scripts | 2 minutes |
| `just gate` | When a piece of work is complete, and once before a pull request is published. The CI workflow runs it too | `check`, then coverage, the minimum Rust version, the licences, the examples in the documentation, the documentation build, and two feature sets: no feature, and all of them | 15 minutes |
| `just release` | Before a release, and at no other time | `gate`, then every feature alone | None |

- **Never run `gate` or `release` inside a loop of fixes.** Run `just check`, and the tests of what changed, with
  `just test-single NAME`.
- **After a failure, do not start again from the top.** Fix it, then run the failed step, every step whose input
  the fix touched, and those that had not run yet. Each step is a recipe, such as `just coverage`. If you cannot
  tell what a step reads, run it. Report which steps ran on which commit. The exception is `release`: it needs one
  complete run on the commit to be released. Run it when you create the pull request of the release, and put its
  result in that pull request.
- **Run one long level at a time on a computer, and keep the build folder between runs.** A new build folder
  compiles everything again.
- **A check that breaks its level's limit** is made faster or moves up a level. `gate` and `release` print the time
  of each step, and `just --time check` does so for `check`.

The `justfile` names each crate that the checks build, with `-p`. `just new feature NAME` adds its crate there.
If you add a crate by hand, add `-p` and its name to each of those lines too. Otherwise no check builds the
crate, and its tests never run.

When behavior changes, its page changes in the same commit.
