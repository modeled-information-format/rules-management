# Documentation

## Specification

| Page | Holds |
|---|---|
| [Requirements](specs/rules-management/requirements.md) | What the server must do |
| [Design](specs/rules-management/design.md) | How it does it, and the decision log |
| [Tasks](specs/rules-management/tasks.md) | The phases and their gates |

## How-to guides

| Page | Holds |
|---|---|
| [Record the rules in each commit](how-to/record-rules-in-commits.md) | The trailer and its Git hook |

## Reference

| Page | Holds |
|---|---|
| [Command line](reference/command-line.md) | Commands, options, files and exit codes |
| [Errors](reference/errors.md) | Every type of problem |

## Decisions

| Record | Status |
|---|---|
| [ADR-001: A hook points the assistant to the rules resource](adr/ADR-001-hook-points-to-rules-resource.md) | Accepted |
| [ADR-002: The nearest layer wins, unless a farther layer locks the rule](adr/ADR-002-nearest-layer-wins-with-locks.md) | Accepted |
| [ADR-003: A new MIF ontology holds rules and preferences](adr/ADR-003-ai-rules-ontology.md) | Accepted |
| [ADR-004: Each statement is one EARS sentence](adr/ADR-004-ears-statements.md) | Accepted |
| [ADR-005: The rules engine is built before the server, apart from the template](adr/ADR-005-engine-before-server.md) | Accepted |
