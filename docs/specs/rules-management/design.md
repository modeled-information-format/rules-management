---
id: 6df4ed93-8b4d-4be5-bee4-218e0477523d
type: semantic
created: '2026-12-31T00:00:00Z'
namespace: specs/rules-management
title: "Design: rules management"
description: "How the server selects, layers and serves rules."
tags:
  - specs
  - mcp
  - ai-rules
relationships:
  - type: relates-to
    target: /docs/specs/rules-management/requirements tasks.md
---

# Design: rules management

Numbers in parentheses refer to the [requirements](requirements.md). Status: **accepted by the owner on 2026-12-31**.

## Overview

```text
organization (OCI) ─┐
user files ─────────┼─► load and check ─► layer: nearest, locks, waivers ─► match categories ─► text
project files ──────┘                                                            ▲
project file (categories, exclusions) ───────────────────────────────────────────┘

session start ─► command hook ─► "the rules are at rules:///assembled" ─► the assistant reads the resource
```

The rules engine is a library of its own that depends on no crate of the template. The server is a thin layer over it, in a project that is
generated from `modelcontextprotocol-reference`. No template crate is changed, as the template's ADR-014 decides.

## Taking updates from the template

The template's plan for immutable crates lets a project replace the template's crates with newer ones. A project that was generated before that
plan is built gets no way to update. So the server is generated only when the record and the check of the template's crates are merged, and the
engine is built first. An update then runs the template's script on a branch, merges the workspace `Cargo.toml` by hand, repairs this project's
crates, and runs `just check`. The owner merges.

What the template has to settle for this:

- A way for a project to add a resource and commands of its own. Its plan names tools and events, and leaves other features open.
- A higher version when `content-oci` is finished. Its script refuses a copy that is not newer.
- Its scripts, pages and workflows are not updated. They are compared by hand.

If the template's plan is late, the engine and its commands still work. If it is dropped, the server is generated once all the same, and later
fixes are copied by hand.

## The ontology

The file is [`ontologies/ai-rules.ontology.yaml`](../../../ontologies/ai-rules.ontology.yaml). The evidence is in
`reports/AI rules ontology evidence.md`.

| Part | Source | What differs |
|---|---|---|
| `ai-rule`, `ai-preference` | Owner. Nearest: MIF `constraint`, Chrome's mandatory and recommended policies | No source defines a preference type for AI |
| `statement` | Owner: EARS, with "shall" in both types | EARS is for requirements on a system. Here the system is "the assistant" |
| `rule_id` | Owner. `id` in sextant-mcp | None |
| `locked` | Owner. Group Policy "Enforced", rustc `forbid` | Group Policy locks a set of settings, not one rule |
| `languages` | GitHub Linguist names | None |
| `technologies` | Open list, as Backstage tags | No closed general list was found |
| `forms` | publiccode.yml `softwareType`, unchanged | Using it to select rules is **our proposal**. It has no value for a command-line tool, which is `standalone/other` |
| `domains` | Open list | **Our proposal**, as a filter |
| `risk_tiers` | Owner: set by each organization | **Our proposal**, as a filter |
| `other` | Owner: "not limited to these" | **Our proposal** |
| `status` | MIF `constraint` | Written there for design constraints |
| `ai-rule-waiver` | Rulebound: rule, reason, owner, expiry | `projects` is **our addition** |
| `risk-scale` | Owner | **Our proposal**, as a document |

There is no strength field: the type says whether an entry is binding. The reason for an entry is the body of its document, and it is
part of the assembled text.

**Tested** with `mif-cli` 0.22.0 and `ontology check --strict`: five example documents pass, and eleven broken ones are
refused, among them a misspelled category and a locked preference. `mif-cli validate` alone does not find these faults, so
the server uses `OntologyCheck` from `mif-ontology`, and reports its undeclared attributes as errors. (1.2)

The program holds the ontology and its two parents, because `mif-rs` contains none.

## Layers

| Layer | Where | Written by the server |
|---|---|---|
| Organization, one or more | OCI artifacts, as mounts of `content-oci` | Never (6.6) |
| User | `$XDG_DATA_HOME/rules-management/rules`, else `~/.local/share/rules-management/rules` | Yes |
| Project | `.config/rules-management/rules` in the project. With trunk reading on, as it is on the trunk | Yes, in the working folder |

The user's file `~/.config/rules-management/config.toml` has one `[[mount]]` table for each artifact, farthest first. A table has the template's keys
`type`, `source`, `domain`, `path` and `key`. The domain is the name of the layer. There is no `kind`, because rules are no content that the
template serves. (2.1 to 2.3)

```toml
[[mount]]
type = "oci"
source = "registry.example/team/rules@sha256:<digest>"
domain = "example-org"
path = "rules"
```

The server, the commands and the Git hooks read the same file, so they cannot have different layers. The template's own options `--mount` and
`--mounts` serve an artifact as ordinary content and add no rules. A project cannot name an organization layer, so a cloned repository cannot bring in a
source of its own. (2.3)

### How an artifact is read

The engine knows no OCI. It has the trait `Artifacts`, and the crate `rules-management-mounts` implements it with the public interface of
`mcpref-content-oci`: `Mounts::check` for the tables, `Limits::tree` for the files after the digest and the signature were checked, and `Fetch` for a registry.

The rules are read again for each request and each commit. So an artifact of a registry is fetched once and kept in
`~/.cache/rules-management/artifacts/`:

- Its digest is checked before it is kept, and again at each read. A damaged copy is fetched again.
- `skopeo` checks a signature during the fetch, and the copy does not hold it. So the name of the copy is made from the registry, the digest, and the
  content of the key or of the policy. A copy that was fetched without the key never counts as signed.
- Nothing is removed by itself, because every project of the user shares the folder.

If one layer cannot be read, there are no rules at all: a set without a locked rule would look complete.

## Assembly

1. Load and check every document. Any fault stops the assembly. (1.2 to 1.5)
2. Keep the active ones. (1.6)
3. For each `rule_id`, find the farthest locked rule. Drop its lock if its own layer has a waiver for this project that has
   not expired. Look again until a lock holds or none is left. (3.2, 3.4)
4. If a lock holds, use that rule. If not, use the nearest entry, unless the project excludes it. (2.4, 2.5, 3.1)
5. Match the winner's categories. A category gives *yes*, *no* or *unknown*. One *no* leaves the entry out. Otherwise one
   *unknown* makes it undecided. (4.2 to 4.6)
6. Write the text in the order of `rule_id`. Each entry has a `###` heading: the one that opens its body, or else its ID. Its line
   is a list item below it, and the rest of the body stands in that item, indented by two spaces, so that it cannot pass for
   another entry. Headings in it move three levels down. (5.3 to 5.5)

Layers come before categories. So when a project replaces a rule with one for other categories, the farther rule does not come back.
A waiver counts through the end of its last day in UTC.

The text, here with trunk reading on:

```markdown
# Rules for this project

Set: 1 rule, 1 preference, 1 undecided. Part 1 of 1.
Project rules: origin/main at 1a2b3c4, 2026-12-31.

## Rules (binding)

### No force-push

- The assistant shall not force-push. `git.no-force-push`, example-org, locked

  A force-push can erase commits that other people rely on.

## Preferences (not binding)

### Short sentences

- When writing prose, the assistant shall keep each sentence under 25 words. `writing.short-sentences`, user

## Undecided

- `rust.no-unwrap` is left out: the project has no risk tier. `.config/rules-management/config.toml` can set it.

## Pending on this branch

- The risk tier would change from none to elevated. It takes effect after a merge and a fetch.

## Notes

- The project excludes `git.no-force-push`. example-org locked it, so the exclusion has no effect.
```

## The project file

`.config/rules-management/config.toml` at the root of the project. With trunk reading on, as it is on the trunk:

```toml
[project]
id = "example-service"
languages = ["Rust"]
technologies = ["axum"]
forms = ["standalone/backend"]
domains = []              # set, and none
# risk_tier is not set, so rules that depend on it are undecided

[project.other]
audience = ["internal"]

[rules]
exclude = ["writing.short-sentences"]
```

An unknown key or a wrong type is an error that names the file and the key. So is a value that could never match, such as a technology in
capitals. A link in the project that leads out of it is refused, and so is every link in
the rules folder on the trunk.

## What clients see

| Part | Kind | Does | Changes something |
|---|---|---|---|
| `rules:///assembled` | Resource | The assembled text. Later parts are `rules:///assembled/2` and so on | No |
| `rules_find_entries` | Tool | Finds entries by text, ID, category or layer, and says why each is or is not used | No |
| `rules_configure_project` | Tool | Asks for missing categories and writes the project file | Yes |
| `rules_save_entry` | Tool | Writes or retires one entry in the user or project layer | Yes |

- Setup is a tool and not part of the resource read. The Claude Code pages that were read do not say whether it can ask a question
  while it reads a resource.
- Forms in MCP are flat. They allow multi-select lists, which is enough for the categories.
- The writing tools need the template's `--allow-writes` and `--audit-file`.
- The server uses standard input/output, and serves the project in whose folder it starts, or `--project FOLDER`.

## Session start

A `command` hook, for `startup`, `resume`, `clear` and `compact`, runs `rules-management hook`. Claude Code skips `mcp_tool` hooks at
launch. The text: (7.1, 7.2)

> The rules and preferences for this project are in the MCP resource `rules:///assembled` on the server `rules-management`. Reading it
> returns the current set.

## Rules follow the trunk

Everything that uses Git has a switch, and each one is off by default. (2.11 to 2.14)

| Switch | On the command line | In the user's file, under `[git]` | When it is off |
|---|---|---|---|
| Trunk reading | `--git-trunk`, `--no-git-trunk` | `trunk = true` | The files in the working folder decide |
| Trailer, and its audit log | `--git-trailer`, `--no-git-trailer` | `trailer = true` | `record` and `record-commit` change nothing |

`--git-trunk-ref REF`, or `trunk_ref` under `[git]`, names another trunk than `origin/HEAD`. (2.7)

With both off, the program never runs `git`. A project file cannot set them, or a branch could turn trunk reading off for itself. The
server, `show` and `record` read the same user's file, so a switch set there holds for all three.

With trunk reading on, the project file and the project layer are read from the trunk and not from the working folder:
the same files that `git show origin/HEAD:.config/rules-management/config.toml` gives. (2.6 to 2.10) The program runs the installed `git`, so
this needs no package. It uses only commands that read objects, and tells Git not to fetch a missing one.

Tested on 2026-12-31 with Git 2.56.1, in throwaway repositories:

| Way | Result |
|---|---|
| **Committed file, read from the trunk** | A branch that lowers its own risk tier still gets the trunk's. A change on the trunk is seen after a fetch, without a merge, also in other worktrees |
| The same, in a shallow clone of one branch | The trunk is missing. Fetching its last commit is enough |
| A branch of its own for rules | A clone has it, but rules and code share no history and no pull request |
| A tag | A clone has it, but it does not move with the trunk |
| A submodule | A plain clone has no files, and it stays at its old commit |
| A ref of its own | A plain clone does not have it |
| Git notes | A plain clone does not have them. An amend and a squash merge lose them |

- A branch that changes rules shows them as pending. `show --working` previews the result. (2.9, 8.3)
- A project with no project file on its trunk uses the working folder, so that a new project can be set up. (2.8)
- In a shallow clone of one branch, the working folder decides too, and the text says so. A build job that needs the trunk's rules has
  to fetch it.

## A record for each commit

With the trailer switched on, the command `record` adds one to the commit message, and a line to the audit log. After the commit, `record-commit`
adds the ID of the commit to the log. Two Git hooks that the user installs can run them. (9.1 to 9.11)

```text
AI-Rules: sha256:5f0c… project@1a2b3c4… example-org@sha256:41ab… +personal
```

The digest covers every entry in force, so its length does not depend on how many there are. The audit log on the computer of the author lists
them, and [its page](../../reference/rules-audit-log.md) says how the digest is computed. The other parts are pointers, so that the shared rules can be read again
without the log:

| Part | How to read the rules again |
|---|---|
| `sha256:<digest>` | The audit log of the author names each entry and the digest of its document. It does not hold the text |
| `project@<commit>` | `git show <commit>:.config/rules-management/rules/<file>`. The same commit holds the project file with the categories |
| `project@this` | The same, with the commit that has the trailer. A commit cannot hold its own ID |
| `project@modified` | Not possible: the rules were not the ones in the commit |
| `<layer>@sha256:<digest>` | The artifact with that digest, while the registry keeps it |
| `+personal` | Only the author has them, and they may have changed since |

- A trailer is part of the commit, so every push and clone carries it. It survived an amend in the test.
- A commit of the trunk stays valid after a squash merge. After `git merge --squash` with the default message, the text of the trailer was
  there, but Git no longer read it as a trailer. A squash also makes `this` point to the squashed commit.
- GitHub's squash merge was tested on 2026-12-31, with eight pull requests in a private repository. With the default settings the text stays, but Git
  reads none of it as a trailer, because GitHub puts `Co-authored-by` lines in a paragraph below it. If the settings use the description or
  only the title of the pull request, the text is lost. A rebase merge keeps the trailer.
- The hook is `commit-msg`, because Git runs it after the message is edited. Git does not run it for `--no-verify`, for a revert without an
  edit, or for a squash in an interactive rebase. (Tested on 2026-12-31 with Git 2.56.1)
- Nothing proves that a set put together again is the one that was served. The version of the program is not recorded.
- The record shows which rules were available. It does not show that an assistant read or followed them.

## Packages

| Package | For | New to the template |
|---|---|---|
| `mif-ontology`, `mif-schema`, `mif-frontmatter` 0.22.0 | Reading and checking documents | Yes |
| `toml_edit` | Writing the project file without losing comments (6.3) | Yes |
| `sha2` | The digests (9.8) | No |
| `getrandom` | The ID of a new document (6.5) | No |
| A list of language names from GitHub Linguist 9.8.2, MIT | Checking languages (4.7) | Yes, as data |

The owner approved these packages on 2026-12-31. Each one passes `cargo deny` before it is added.

## Limits to know about

| Limit | Consequence |
|---|---|
| Nothing makes the assistant read the resource, or obey it | The hook makes it likely. Phase 1 measures it before the rest is built |
| A project sets its own categories and ID | It can avoid a locked rule by claiming a lower risk tier, or claim another project's waiver. With trunk reading on, such a change needs a merge, and review of that merge is the control. With it off, nothing holds the change back |
| An organization cannot turn trunk reading on for its members | Each user decides. Teams that rely on locks should agree to turn it on |
| The trunk is as old as the last fetch | The text names its commit and date |
| A user can leave out an organization layer | The lock protects against drift, not against a person who controls the computer |
| Project rules come with a cloned repository | They steer the assistant, as a `CLAUDE.md` does. The text names the layer of each entry |

## Testing

Fixtures are invented. Each rule of layers, locks, waivers and matching has a test that fails without it. Every combination of four layers
tests that a held lock always wins. A real Claude Code session tests the hook and the resource.

## Decision log

| # | Decision | Basis |
|---|---|---|
| D1 | A hook tells the assistant to read the resource, which returns the assembled text | Owner, 2026-12-31 |
| D2 | Build to the interface of `content-oci` as if it were finished | Owner, 2026-12-31 |
| D3 | Nearest layer wins, with locks | Owner, 2026-12-31 |
| D4 | A new ontology, `ai-rules` | Owner, 2026-12-31 |
| D5 | Two types, rule and preference | Owner, 2026-12-31 |
| D6 | EARS, with "shall" for both types | Owner, 2026-12-31 |
| D7 | A readable, permanent rule ID | Owner, 2026-12-31 |
| D8 | Each organization sets its risk scale | Owner, 2026-12-31 |
| D9 | An unset category is asked for, and reported until then | Owner, 2026-12-31 |
| D10 | Purpose is two fields: form and domain | Owner, 2026-12-31 |
| D11 | Only the locking layer grants a waiver, with reason, owner and expiry | Owner, 2026-12-31 |
| D12 | No strength field | Derived from D5 and D6 |
| D13 | A preference cannot be locked | Derived from D5: it is not binding |
| D14 | Both types are semantic, and extend only `mif-base` and `shared-traits` | Derived from the evidence report |
| D15 | A rule lists its risk tiers. There is no "or higher" | Derived: no source defines such a match |
| D16 | The farther of two locks wins | Derived from D3, as in CSS and Group Policy |
| D17 | A bad document stops the assembly | Derived from the template's ADR-010 |
| D18 | Only the user or the command line names organization layers | Derived: safety against cloned repositories |
| D19 | The ontology stays in this project for now | Derived from the evidence report |
| D20 | Add `mif-ontology`, `mif-schema`, `mif-frontmatter` and `toml_edit` | Owner, 2026-12-31 |
| D21 | The function that reads a mount's files goes into the template. It is being developed there | Owner, 2026-12-31 |
| D22 | The project file is a committed file. The record for each commit is off by default, in a later phase. ~~It is a Git note~~: see D25 | Owner, 2026-12-31 |
| D23 | ~~The record holds digests, layer names, the tier and rule IDs~~. ~~It holds the digest of the set alone~~: see D30 | Derived from D25, and replaced |
| D24 | The trunk decides the project file and project rules. Changes on a branch are pending. Only when switched on: see D28 | Owner, 2026-12-31 |
| D25 | The record is a commit trailer | Owner, 2026-12-31. It replaces the note in D22 |
| D26 | Only the user or the command line names another trunk | Derived from D24, as in D18 |
| D27 | Without a project file on the trunk, the working folder decides | Derived: setup of a new project |
| D28 | Trunk reading and the trailer are switched on or off by a flag, and are not always on | Owner, 2026-12-31 |
| D29 | Two switches, both off by default, set by the user or the command line and never by a project file | Derived from D28 and D18 |
| D30 | The trailer points to the rules: the commit of the project's rules, the digest of each organization layer, and a mark for personal rules. There is no digest of the set | Owner, 2026-12-31 |
| D31 | Build the engine first, apart from the template. Generate the server when the template can update it | Owner, 2026-12-31 |
| D32 | `trunk_ref` and `--git-trunk-ref` name another trunk | Derived from 2.7 and D26 |
| D33 | `show` prints the text also when its output is not a terminal. `hook` prints there the JSON that Claude Code reads | Derived from 8.2, and from the form that phase 1 tested |
| D34 | The project is the nearest folder upward with a project file or a `.git`. The home folder is no project | Derived: its `.config` holds the user's own file |
| D35 | A user's file with `layers` is refused until a version can read them | Derived from D17: nothing is left out in silence |
| D36 | If Git is missing or refuses the repository, the program stops. It uses the working folder only if there is no repository, no trunk or no project file on it | Derived from 2.8 |
| D37 | A risk tier is refused if no layer has a risk scale | Derived from 4.7: a misspelled tier would leave a rule out in silence |
| D38 | A text is split between entries, and never inside one. A single entry that is longer than the limit has a part of its own | Derived from 5.6 |
| D39 | `show` prints the first part, and `--part` another one | Derived from 5.6 and 8.2 |
| D40 | The engine and its commands also use `clap`, `jiff`, `serde`, `serde_json`, `thiserror` and `toml`, which the template uses | Owner, 2026-12-31, as "basic ones the template already uses" when phase 2 was started. Only `clap` and `serde` were named in the question |
| D41 | The trunk is a branch. A tag with the same name does not count | Derived from 2.7: a tag needs no review |
| D42 | A waiver with an `effective_date` counts from that day | Derived from the trait `renewable` |
| D43 | If the trunk has a link in place of `.config` or of the folder in it, the working folder decides, and the text says so | Derived from 2.8 |
| D44 | `this` means that the commit gives the same rules, not the same bytes. Git may change line ends | Derived from 9.2 |
| D45 | An empty message or an unchanged template gets no trailer, because Git would then make a commit that was given up | Derived from 9.4 |
| D46 | `record` ends with 0 when it cannot make the trailer | Derived from 9.4 |
| D47 | A project outside the repository of the commit gets no trailer | Derived from 9.2: the ID would name a commit of another repository |
| D48 | Tool results are short Markdown text. Programs use the command line with `--format json` | Owner, 2027-01-01 |
| D49 | The trailer starts with one digest of all entries in force, and keeps the pointers of D30. This replaces "There is no digest of the set" in D30 | Owner, 2027-01-01 |
| D50 | The audit log records which rules are behind the digest when a trailer is set, and not when a session reads the rules | Owner, 2027-01-01 |
| D51 | A second hook, `post-commit`, records the ID of the commit | Owner, 2027-01-01 |
| D52 | The digest is made from the digest of each document, its layer and its ID, and reads CRLF as LF | Derived from 9.8 and 9.9: anyone can compute it again from the log, and Git may change line ends |
| D53 | The audit log of the trailer is `audit.jsonl` in the state folder, apart from the file of the server | Derived from 9.9: a Git hook runs without the server, and the folder needs no setting |
| D54 | The log is written before the trailer, and without it there is no trailer | Derived from 9.9: no commit has a digest that the log does not know |
| D55 | A change of the text below an entry, which the trailer did not see before, makes `project@modified` if it is not in the commit | Derived from D52: the commit does not have that document |
| D56 | The command line moved into the program crate of the template, so that there is one program | Derived from 8.1 and 8.2 |
| D57 | `rules_save_entry` shows the whole entry and asks for a yes or no, and `rules_configure_project` asks one form for all missing categories | Derived from 6.1, 6.5 and 6.7 |
| D58 | Problems with rules have a page of their own, `rules-errors.md` | Derived: the template tests that `errors.md` lists exactly the problems of its server |
| D59 | The user's file names each organization layer with a `[[mount]]` table, in the order of the layers. This replaces the list `layers` and the addresses on the command line, and D35 | Owner, 2027-01-01 |
| D60 | An artifact can come from a folder or from a registry | Owner, 2027-01-01 |
| D61 | A fetched artifact is kept in the cache folder. Its name there depends on the key or the policy | Derived from D60, 5.2 and 9.1: the rules are read at each request and commit |
| D62 | An artifact without a document, or one that cannot be read, stops the assembly | Derived from D17: nothing is left out in silence |
| D63 | The user's own file allows the registry that it names | Derived from 2.3: nobody else can write there |
| D64 | Only a build with the feature `content-oci` can read organization layers. Another one refuses a user's file with `[[mount]]` | Derived from D17, and from the template's check that no other build holds code that reads archives |
| D65 | The assembled text holds the body of each entry below its statement, indented | Owner, 2027-01-01 |
