---
id: 214b1afd-ccf0-4f61-8a32-3e6f21d65699
type: semantic
created: '2026-12-31T00:00:00Z'
namespace: reference/cli
modified: '2027-01-01T00:00:00Z'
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
rules-management record [SOURCE OPTIONS] [--audit-file FILE] FILE
rules-management record-commit [SOURCE OPTIONS] [--audit-file FILE]
rules-management hook  [--format FORMAT]
rules-management stdio [SERVER OPTIONS]
```

## Commands

| Command | Reads | Prints |
|---|---|---|
| `check` | Every layer and the project file, in the working folder and, with trunk reading on, on the trunk | Every fault |
| `show` | The same | The rules for the project |
| `record` | The same, the index, and the commit message in `FILE` | Nothing. It adds [the trailer](#the-trailer) to `FILE` and a line to [the audit log](rules-audit-log.md), if the trailer is on |
| `record-commit` | The last commit | Nothing. It adds the ID of the commit to the audit log, if the trailer is on and the commit has one |
| `hook` | Nothing | Where the rules are, for a session start |
| `stdio` | Every layer and the project file, at each request | Messages to its client. See [the MCP server](mcp-server.md) |

## Command options

| Option | Command | Type | Default | Description |
|---|---|---|---|---|
| `--format` | `check`, `show`, `hook` | `pretty` or `json` | `show`: `pretty`. Others: `pretty` on a terminal, else `json` | The form of the output. The JSON of `hook` is the form that Claude Code reads |
| `--working` | `show` | Flag | Off | Uses the project's files in the working folder, also with trunk reading on |
| `--part` | `show` | Number from 1 | 1 | The part to print. A text of more than 25,000 characters has several, and each part says how many |
| `--audit-file` | `record`, `record-commit` | File | `~/.local/state/rules-management/audit.jsonl` | The [audit log](rules-audit-log.md) that gets the line |

## Source options

They belong to `check`, `show`, `record` and `record-commit`, and stand after the command.

| Option | Type | Default | Description |
|---|---|---|---|
| `--project` | Folder | The nearest folder upward, below the home folder, with a project file or a `.git`; else the current folder | The project. The home folder is never a project, nor is another folder whose `.config` holds the user's own file |
| `--git-trunk`, `--no-git-trunk` | Flags | Off | Reads the project's rules from the trunk. Runs `git`, and never fetches |
| `--git-trunk-ref` | Git ref | The branch that `origin/HEAD` names | The trunk: a branch, and never a tag. An error if trunk reading is off |
| `--git-trailer`, `--no-git-trailer` | Flags | Off | Lets `record` add the trailer. Runs `git` |

An option on the command line wins over the user's file. Of two switches that disagree, the last one wins.

## The trailer

`record` adds one line to a commit message, and replaces its own older ones. Example, with short digests:

```text
AI-Rules: sha256:5f0c project@this example-org@sha256:41ab +personal
```

| Part | Present | Description |
|---|---|---|
| `sha256:DIGEST` | Always | The [digest of every rule in force](rules-audit-log.md#the-digests), from the organization, the user and the project. The audit log lists them |
| `project@ID` | Rules read from the trunk | The full ID of the trunk's commit |
| `project@this` | Rules read from the working folder | The commit with the trailer has the same rules |
| `project@modified` | Rules read from the working folder | The commit has other rules, or none |
| `project@none` | Always possible | The project has no project file and no rules |
| `LAYER@DIGEST` | For each organization layer | The digest of its artifact |
| `+personal` | If the set has an entry of the user | Its rules are part of the digest, and named only in the audit log |

`record` finds the repository from the current folder, and not from `GIT_DIR`. If it cannot make the trailer, it prints a problem, leaves `FILE` as it is, and
ends with 0. An empty message, one with only a sign-off, and an unchanged `commit.template` get no trailer. A template named with `git commit -t` and a
form named with `git commit --cleanup` are not recognized. With `core.commentChar=auto`, a message has no trailer if it is not clear which lines are comments.

Commits for which Git 2.56.1 did not run a `commit-msg` hook in a test, so they get no new trailer:

| Command | Result |
|---|---|
| `git commit --no-verify` | No trailer |
| `git revert --no-edit` | No trailer |
| `git rebase -i` with `squash` | The trailers of the squashed commits stay in the text. Git reads the last one |

### After a merge on GitHub

Tested on 2026-12-31 with `gh pr merge` in a private repository. "Read" means that `%(trailers)` of `git log` finds the trailer.

| Merge | Default message in the repository's settings | Text in the commit | Read |
|---|---|---|---|
| Squash, one commit | Commit messages, which is GitHub's default | One line | No |
| Squash, several commits | The same | One line for each commit | No |
| Squash | Pull request title and description | None | No |
| Squash | Pull request title | None | No |
| Rebase | Any | As before the merge | Yes |

In each squash merge of the test, GitHub added a paragraph with `Co-authored-by` lines at the end, and Git reads only the last paragraph. In a
squashed commit, `this` means that commit.

## Environment variables

| Name | Type | Default | Description |
|---|---|---|---|
| `HOME` | Full path | None | The home folder. `USERPROFILE` is read if it is not set |
| `GIT_EDITOR` | Command | None | The value `:` tells `record` that the message went through no editor. Git sets it for a hook |
| `GIT_INDEX_FILE` | Path | The index of the repository | The index that `record` compares with. Git sets it for a hook |
| `XDG_CONFIG_HOME` | Full path | `~/.config` | The folder above the user's file |
| `XDG_DATA_HOME` | Full path | `~/.local/share` | The folder above the user's rules |
| `XDG_STATE_HOME` | Full path | `~/.local/state` | The folder above the audit log |

A value of `HOME` or of an `XDG` variable that is empty or not a full path is ignored.

## Files

| Path | Access | Description |
|---|---|---|
| `~/.config/rules-management/config.toml` | Read | The user's file |
| `~/.local/share/rules-management/rules/**/*.md` | Read. The tool `rules_save_entry` writes | The user's rules |
| `~/.local/state/rules-management/audit.jsonl` | Write | The [audit log](rules-audit-log.md) of the trailer |
| `~/.cache/rules-management/artifacts/` | Write | One copy of each artifact that was fetched from a registry. Each read checks its digest again. The folder can be deleted |
| `.config/rules-management/config.toml` in the project | Read | The [project file](project-file.md) |
| `.config/rules-management/rules/**/*.md` in the project | Read | The project's rules |

Each `.md` file in a rules folder is a MIF document of the ontology `ai-rules`. Other files
and hidden ones are ignored. In a project, a link that leads out of it is an error. On the trunk, every link in the rules folder is one.

## The user's file

| Key | Type | Default | Description |
|---|---|---|---|
| `git.trunk` | Boolean | `false` | As `--git-trunk` |
| `git.trailer` | Boolean | `false` | As `--git-trailer` |
| `git.trunk_ref` | String | None | As `--git-trunk-ref` |
| `mount` | List of tables | Empty | The organization layers, farthest first |
| `registry.auth_file` | Path | None | The file of credentials that `skopeo` gets. This program does not read it |
| `registry.policy` | Path | The policy of the system | The signature policy that `skopeo` gets for a mount without a `key` |

Each `[[mount]]` table names the OCI artifact of one organization layer:

| Key | Required | Description |
|---|---|---|
| `type` | Yes | `oci` |
| `source` | Yes | A folder with an OCI layout, or a registry with its repository, then `@sha256:` and the digest of the manifest |
| `domain` | Yes | The name of the layer: 1 to 63 lower-case letters, digits and hyphens. Not `user` or `project` |
| `path` | No | The folder of the rules in the artifact. Without it, the whole artifact |
| `key` | No | A file with the public key of a `cosign` signature that the artifact must have |

A path that starts with `~/` is in the home folder. One that starts with `./` or `../` is relative to the user's file, and so is any other relative path of
`key`, `auth_file` and `policy`.

An artifact has at most 10,000 files and 64 MiB. In it, other files than `.md` and hidden ones are ignored, and a link is an error. An artifact from a registry is fetched with the program
`skopeo` when it is first needed, and then kept. `skopeo` checks a signature or a policy only during the fetch. A change of the file in `key` or `registry.policy` leads to a new fetch. A change of the policy of
the system, or of a file that a policy names, does not: delete the cache folder after it. If one layer cannot be read, the program gives no rules at all.

## Exit codes

| Code | Description |
|---|---|
| 0 | Done. Also when `record` or `record-commit` could not do its work |
| 1 | `check` found a fault |
| 2 | The command line is wrong, or there is no such part |
| 4 | A file or folder is missing or not valid |
| 5 | Git failed, an artifact could not be fetched, or the output could not be written |
| 70 | A bug |

Each problem behind the codes 2 to 70 is described in [errors with rules](rules-errors.md), or for `stdio` in [errors of the server](errors.md). Wrong options of the other commands have no page.

## Examples

```text
rules-management check --format pretty
rules-management show --git-trunk
rules-management show --project ../example-service --part 2
rules-management record .git/COMMIT_EDITMSG
```
