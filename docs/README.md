# Documentation

## Specification

| Page | Holds |
|---|---|
| [Requirements](specs/rules-management/requirements.md) | What the server must do |
| [Design](specs/rules-management/design.md) | How it does it, and the decision log |
| [Tasks](specs/rules-management/tasks.md) | The phases and their gates |
| [Evidence](specs/rules-management/evidence.md) | The tests that show each requirement |

## Tutorial

| Page | Holds |
|---|---|
| [Your first rule](tutorials/first-rule.md) | A rule, a project, and the text that an assistant gets |

## How-to guides

| Page | Holds |
|---|---|
| [Connect Claude Code](how-to/connect-claude-code.md) | The server and the session start hook |
| [Lock a rule](how-to/lock-a-rule.md) | A rule that no nearer layer can change |
| [Waive a locked rule](how-to/waive-a-locked-rule.md) | An exception for one project, with a last day |
| [Publish the rules of an organization](how-to/publish-organization-rules.md) | An OCI artifact with rules, in a registry |
| [Use the rules of an organization](how-to/use-organization-rules.md) | The artifact in your own file |
| [Record the rules in each commit](how-to/record-rules-in-commits.md) | The trailer, its Git hooks, and the log of the rules behind it |
| [Take an update from the template](how-to/update-from-the-template.md) | Newer crates of the template |

## Reference

| Page | Holds |
|---|---|
| [Command line](reference/command-line.md) | Commands, options, files and exit codes |
| [Errors with rules](reference/rules-errors.md) | Problems with rules and with the files that hold them |
| [Errors of the server](reference/errors.md) | Problems that stop the server |
| [MCP server](reference/mcp-server.md) | The resource, the tools, and the options of the server |
| [Project file](reference/project-file.md) | What a project says about itself |
| [Audit log of the trailer](reference/rules-audit-log.md) | Which rules are behind the digest in a commit |
| [Logs](reference/logs.md) | The log and the audit log of the server |
| [Names of the template](reference/template-names.md) | Where the name `mcpref` stays |

## Decisions

| Record | Status |
|---|---|
| [ADR-001: A hook points the assistant to the rules resource](adr/ADR-001-hook-points-to-rules-resource.md) | Accepted |
| [ADR-002: The nearest layer wins, unless a farther layer locks the rule](adr/ADR-002-nearest-layer-wins-with-locks.md) | Accepted |
| [ADR-003: A new MIF ontology holds rules and preferences](adr/ADR-003-ai-rules-ontology.md) | Accepted |
| [ADR-004: Each statement is one EARS sentence](adr/ADR-004-ears-statements.md) | Accepted |
| [ADR-005: The rules engine is built before the server, apart from the template](adr/ADR-005-engine-before-server.md) | Accepted |
