---
id: a02e7fae-d0b7-4a16-bd02-fbfa923d7379
type: procedural
created: '2026-12-31T00:00:00Z'
namespace: specs/rules-management
title: "Tasks: rules management"
description: "Five phases and an optional sixth, each with a gate."
tags:
  - specs
  - mcp
  - ai-rules
relationships:
  - type: relates-to
    target: /docs/specs/rules-management/requirements design.md
---

# Tasks: rules management

Numbers in parentheses are [requirements](requirements.md). Each phase ends with a gate. If a gate fails, stop and report. Every
safety rule gets a test that is seen to fail first.

Phases 1 to 3 need nothing from the template that is not there today. Phases 4 and 5 wait for it.

## Phase 1: Does the assistant read the rules?

- [x] 1.1 The owner accepts the requirements and the design. No code
- [x] 1.2 Decision records for D1, D3, D4, D6 and D31
- [x] 1.3 In a throwaway project from the template of today: a fixed text at `rules:///assembled`, and a hook that points to it. None of this
  code is kept (5.1, 7.1, 7.2)

**Gate:** in 20 new Claude Code sessions with an ordinary first request, the assistant reads the resource in at least 19. If not, stop:
the owner decides on another way to deliver the text.

**Result, 2026-12-31: passed.** All 20 sessions read the resource, each before it changed a file. The setup was clean: project settings only,
with no personal instructions. Ten more sessions with the owner's own settings read it too. All ran in Claude Code 2.1.358 in print mode, with
Opus 5.6. Interactive sessions and other models were not tested.

## Phase 2: The engine

A Rust workspace in this repository: a library, `rules-management-engine`, and a small program for `check`, `show` and `hook`. It has the
lints and checks of the template, and depends on no crate of it.

- [x] 2.1 The workspace and its checks, with the approved packages
- [x] 2.2 Load and check documents, with the ontology in the program (1.1 to 1.6)
- [x] 2.3 Layers from folders: order, replacement and exclusion (2.1, 2.4, 2.5)
- [x] 2.4 Locks and waivers. A folder stands in for an organization layer in the tests (3.1 to 3.6)
- [x] 2.5 The switches, both off. Tests: with both off no `git` runs, and a project file that sets one is refused (2.11 to 2.14)
- [x] 2.6 The trunk: reading, the fallback, pending changes. Tests: a branch that lowers its tier, a worktree, and a shallow clone
  (2.6 to 2.10)
- [x] 2.7 The commands `check`, `show` and `hook` (7.3, 8.1 to 8.3)

**Gate:** the checks pass, and `show` gives the expected text for an example with an organization, a user and a project layer. A branch
that lowers its own risk tier gets the trunk's rules with the switch on, and its own with it off.

**Result, 2026-12-31: passed.** `just check` ends without an error. The text for the three layers is tested in the library with the function
that `show` calls, because the program cannot read an organization layer before phase 5. The branch is tested with the program and real Git
repositories. Each of 14 safety rules was broken on purpose, and a test failed each time.

The gate needed the project file and the matching of categories, so 3.1 and a part of 3.2 were built here.

## Phase 3: Categories

- [x] 3.1 The project file (4.1, 4.6). Built in phase 2
- [x] 3.2 Languages and risk scales (4.7, 4.8). Matching and undecided entries (4.2 to 4.6) were built in phase 2
- [x] 3.3 The full text, in parts, and its speed (5.2 to 5.7)

**Gate:** the checks pass. Two example projects with different categories get different sets from the same layers.

**Result, 2026-12-31: passed.** `just gate` ends without an error. A Rust project and a Go project get different rules from the same two layers.
The release build prints 1,000 documents in about 0.05 seconds on the owner's computer.

## Phase 4: The server

Made from the template's commit `0a86847`.

- [x] 4.1 Generate the project with `stdio`, `tools`, `resources`, `input` and `content-oci`, and move the engine in
- [x] 4.2 The resource from the engine, in place of the fixed text (5.1)
- [x] 4.3 `rules_find_entries` (6.8)
- [x] 4.4 `rules_configure_project` with elicitation (6.1 to 6.4, 6.7)
- [x] 4.5 `rules_save_entry` (6.5 to 6.7, 6.9)
- [x] 4.6 A tutorial, how-to pages for a lock and a waiver, and a reference page of the project file
- [x] 4.7 One digest of all rules in the trailer, and an audit log that names them (9.8 to 9.11)

**Gate:** `just gate` passes. In a real Claude Code session, in a project with no project file on its trunk, setup asks for a missing risk
tier, and the next read includes the rule that was undecided.

## Phase 5: Organization layers from OCI

Waits for the mounts of the template's `content-oci`, and for its way to read a mount's files.

- [x] 5.1 Take the template's update, and check that the interface gives what the design asks for. It was in the copy of phase 4, `0a86847`
- [x] 5.2 Organization layers from mounts (2.2, 2.3)
- [x] 5.3 A how-to page for a layer image
- [x] 5.4 One command that prints the evidence for each requirement from a fresh clone: `just evidence`

**Gate:** `just gate` passes, and a locked rule from a real artifact holds in a real session.

## Phase 6, optional: A record for each commit

- [x] 6.1 The command `record`, behind its switch. Tests: each value of `project@`, and no name or text of a personal rule (9.1 to 9.7)
- [x] 6.2 Test the trailer through GitHub's squash merge, and write a how-to page for the Git hook that says what the test found

**Gate:** `just gate` passes. In a test repository, after the project's rules have changed, the older ones can be read again from the trailer of an older commit, and with the
switch off no message changes.
