---
id: 5da84288-fce3-4e94-88ae-963bbc67be47
type: semantic
created: '2027-01-01T00:00:00Z'
namespace: reference/mcp
title: "MCP server: rules-management"
description: "The resource, the tools, and the options of the server."
tags:
  - reference
  - mcp
relationships:
  - type: relates-to
    target: /docs/reference/command-line.md
  - type: relates-to
    target: /docs/specs/rules-management/design.md
---

# MCP server

`rules-management stdio` serves one client over standard input and output, for one project. It speaks MCP of the revision 2026-07-28.

## Synopsis

```text
rules-management stdio [--project FOLDER] [--git-trunk] [--allow-writes --audit-file FILE] [OTHER OPTIONS]
```

## Resource

| Address | Type | Holds |
|---|---|---|
| `rules:///assembled` | `text/markdown` | The rules and preferences in force for the project |
| `rules:///assembled/{part}` | `text/markdown` | A later part, from 2, of a text longer than 25,000 characters |

Each reading assembles the rules again, so a changed file counts at once. If the rules have a fault, the reading fails with a
[problem](rules-errors.md) in the `data` of the error.

## Tools

Every result is short Markdown text. For data in JSON, use [the command line](command-line.md).

| Tool | Changes something | Asks the user | Does |
|---|---|---|---|
| `rules_find_entries` | No | No | Finds entries in every layer, and says for each one whether it is in force, and if not, why |
| `rules_configure_project` | The [project file](project-file.md) | Yes, in a form | Asks for the categories that would settle the undecided entries |
| `rules_save_entry` | One file in the user or project layer | Yes, for a yes or no | Adds, replaces or retires one entry |

The tools that change something are listed only with `--allow-writes`. If the user declines, or the client cannot show a form, nothing is written.
No tool changes an organization layer.

### Arguments of rules_find_entries

Each argument is optional, and an entry has to fit all that are given.

| Argument | Type | Description |
|---|---|---|
| `text` | String | Words in the ID or the statement, in any case |
| `rule_id` | String | The exact ID |
| `category` | String | `languages`, `technologies`, `forms`, `domains`, `risk_tiers`, or a name of your own |
| `value` | String | A value in that category, or in any category if none is given |
| `layer` | String | The name of a layer, such as `user` or `project` |
| `cursor` | String | The cursor from the page before. A page has at most 20,000 characters |

### Arguments of rules_configure_project

None. The form has one field for each category that is missing. A field that is left open stays undecided. "None of these" writes an empty
list, which means that the project has none.

### Arguments of rules_save_entry

| Argument | Type | Required | Description |
|---|---|---|---|
| `layer` | `user` or `project` | Yes | Whose entry it is |
| `rule_id` | String | Yes | The permanent ID. An entry of the layer with this ID is replaced |
| `action` | Object with `save` or `retire` | Yes | `retire` is an empty object: the document stays, with the status `retired` |
| `action.save.kind` | `rule` or `preference` | Yes | Whether the entry is binding |
| `action.save.title` | String | Yes | A short name for people |
| `action.save.statement` | String | Yes | One sentence with one "shall" |
| `action.save.reason` | String | Yes | The text of the document |
| `action.save.locked` | Boolean | No, default `false` | For a rule: no nearer layer can replace or exclude it |
| `action.save.applies_to` | Object | No, default every project | Lists under `languages`, `technologies`, `forms`, `domains` and `risk_tiers`, and an object `other` |

The entry and the set are checked before the user is asked. A replaced document keeps its `id`, its `created` and its other fields.

## Options

| Option | Default | Description |
|---|---|---|
| `--project`, `--git-trunk`, `--no-git-trunk`, `--git-trunk-ref` | As for the commands | See [source options](command-line.md#source-options) |
| `--allow-writes` | Off | Lists the tools that change something. Needs `--audit-file` |
| `--audit-file` | None | The file for [the record of every change](logs.md#the-audit-log). Its folder has to exist |
| `--log-file` | Standard error | The file for [the log](logs.md) |
| `--log-level` | `info` | `off`, `error`, `warn`, `info` or `debug` |
| `--max-calls` | 32 | Tool calls at once, from 1 to 256 |
| `--max-result-characters` | 25,000 | The longest result of a tool that only reads |
| `--state-key-file` | A new key at each start | The key that signs what a client keeps while the user answers |

`rules-management stdio --help` also lists options for content and mounts. They come from the template, and do not add rules. Organization layers are named in [the user's file](command-line.md#the-users-file).
