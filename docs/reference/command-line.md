---
id: 214b1afd-ccf0-4f61-8a32-3e6f21d65699
type: semantic
created: '2026-12-31T00:00:00Z'
namespace: reference/cli
title: "Command line: rules-management"
description: "Commands, options, files and exit codes."
tags:
  - reference
  - cli
relationships:
  - type: relates-to
    target: /docs/specs/rules-management/design.md
---

# Command line

The program `rules-management` checks and prints the rules and preferences for AI assistants in a project.

## Synopsis

```text
rules-management check [SOURCE OPTIONS] [--format FORMAT]
rules-management show  [SOURCE OPTIONS] [--working] [--part NUMBER] [--format FORMAT]
rules-management hook [--format FORMAT]
```

## Commands

| Command | Reads | Prints |
|---|---|---|
| `check` | Every layer and the project file, in the working folder and, with trunk reading on, on the trunk | Every fault |
| `show` | The same | The rules for the project |
| `hook` | Nothing | Where the rules are, for a session start |

## Command options

| Option | Command | Type | Default | Description |
|---|---|---|---|---|
| `--format` | All | `pretty` or `json` | `show`: `pretty`. Others: `pretty` on a terminal, else `json` | The form of the output. The JSON of `hook` is the form that Claude Code reads |
| `--working` | `show` | Flag | Off | Uses the project's files in the working folder, also with trunk reading on |
| `--part` | `show` | Number from 1 | 1 | The part to print. A text of more than 25,000 characters has several, and each part says how many |

## Source options

They belong to `check` and `show`, and stand after the command.

| Option | Type | Default | Description |
|---|---|---|---|
| `--project` | Folder | The nearest folder upward, below the home folder, with a project file or a `.git`; else the current folder | The project. The home folder is never a project, nor is another folder whose `.config` holds the user's own file |
| `--git-trunk`, `--no-git-trunk` | Flags | Off | Reads the project's rules from the trunk. Runs `git`, and never fetches |
| `--git-trunk-ref` | Git ref | The branch that `origin/HEAD` names | The trunk: a branch, and never a tag. An error if trunk reading is off |
| `--git-trailer`, `--no-git-trailer` | Flags | Off | No command uses it yet |

An option on the command line wins over the user's file. Of two switches that disagree, the last one wins.

## Environment variables

| Name | Type | Default | Description |
|---|---|---|---|
| `HOME` | Full path | None | The home folder. `USERPROFILE` is read if it is not set |
| `XDG_CONFIG_HOME` | Full path | `~/.config` | The folder above the user's file |
| `XDG_DATA_HOME` | Full path | `~/.local/share` | The folder above the user's rules |

A value that is empty or not a full path is ignored.

## Files

| Path | Access | Description |
|---|---|---|
| `~/.config/rules-management/config.toml` | Read | The user's file |
| `~/.local/share/rules-management/rules/**/*.md` | Read | The user's rules |
| `.config/rules-management/config.toml` in the project | Read | The project file |
| `.config/rules-management/rules/**/*.md` in the project | Read | The project's rules |

Each `.md` file in a rules folder is a MIF document of the ontology `ai-rules`. Other files
and hidden ones are ignored. In a project, a link that leads out of it is an error. On the trunk, every link in the rules folder is one.

## The user's file

| Key | Type | Default | Description |
|---|---|---|---|
| `git.trunk` | Boolean | `false` | As `--git-trunk` |
| `git.trailer` | Boolean | `false` | As `--git-trailer` |
| `git.trunk_ref` | String | None | As `--git-trunk-ref` |
| `layers` | List of names | Empty | Organization layers. This version refuses a list with a name in it |

## The project file

| Key | Type | Default | Values |
|---|---|---|---|
| `project.id` | String | None | Lower-case letters, digits and hyphens |
| `project.languages` | List | Not set | Names from GitHub Linguist 9.8.2, such as `Rust` |
| `project.technologies` | List | Not set | Names in lower case, without spaces |
| `project.forms` | List | Not set | `standalone/mobile`, `standalone/iot`, `standalone/desktop`, `standalone/web`, `standalone/backend`, `standalone/other`, `addon`, `library`, `configurationFiles` |
| `project.domains` | List | Not set | Lower-case letters, digits and hyphens |
| `project.risk_tier` | String | Not set | A tier of the risk scale, which is a document in one of the layers |
| `project.other.NAME` | List | Not set | Any text |
| `rules.exclude` | List | Empty | Rule IDs |

A key that is not in these tables is an error. `git` and `layers` are errors in a project file.

## Exit codes

| Code | Description |
|---|---|
| 0 | Done |
| 1 | `check` found a fault |
| 2 | The command line is wrong, or there is no such part |
| 4 | A file or folder is missing or not valid |
| 5 | Git failed, or the output could not be written |
| 70 | A bug |

Each problem behind the codes 2 to 70 is described in [errors](errors.md), except wrong options.

## Examples

```text
rules-management check --format pretty
rules-management show --git-trunk
rules-management show --project ../example-service --part 2
```
