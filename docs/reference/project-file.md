---
id: 97e75759-fde4-4d06-bad7-d56231abc479
type: semantic
created: '2027-01-01T00:00:00Z'
namespace: reference/config
title: "Project file"
description: "Every key of .config/rules-management/config.toml in a project."
tags:
  - reference
  - configuration
relationships:
  - type: relates-to
    target: /docs/reference/command-line.md
  - type: relates-to
    target: /docs/specs/rules-management/design.md
---

# Project file

`.config/rules-management/config.toml`, in the root folder of a project, says what the project is. The program compares it with the
categories of each entry.

## Example

```toml
[project]
id = "example-service"
languages = ["Rust"]
technologies = ["axum"]
forms = ["standalone/backend"]
domains = []
risk_tier = "contained"

[project.other]
audience = ["internal"]

[rules]
exclude = ["writing.short-sentences"]
```

## Keys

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

## How a category counts

| In the project file | An entry that asks for the category |
|---|---|
| Not set | Is undecided, and left out |
| An empty list | Does not fit |
| A list with one of its values | Fits, if every other category that it asks for does too |
| A list with other values | Does not fit |

An entry without categories fits every project.

## Faults

A key that is not on this page is an error. `git` and `layers` are errors too, because they belong to
[the user's file](command-line.md#the-users-file). So is a value that could never match, such as a technology in capitals. A link that leads out of the project is refused.

## Who writes it

People, and the tool `rules_configure_project` of [the MCP server](mcp-server.md#tools), which keeps comments and other keys. With trunk reading
on, the file on the trunk decides, and a change counts after it is merged and fetched.
