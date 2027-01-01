---
id: 2aa95160-0ffa-4424-9da2-29f1cad4de11
type: procedural
created: '2027-01-01T00:00:00Z'
namespace: how-to/mcp
title: "How to connect Claude Code"
description: "Add the server and a session start hook, so that each session knows where the rules are."
tags:
  - how-to
  - claude-code
relationships:
  - type: relates-to
    target: /docs/reference/mcp-server.md
---

# How to connect Claude Code

Do this once for each computer, so that Claude Code can read the rules of every project that you open.

## Before you start

- `rules-management` is on your `PATH`.
- `claude --version` prints a version.

## Steps

1. Make the folder for the record of changes:

   ```sh
   mkdir -p ~/.local/state/rules-management
   ```

2. Add the server for all your projects:

   ```sh
   claude mcp add --scope user rules-management -- rules-management stdio \
     --allow-writes --audit-file ~/.local/state/rules-management/server.jsonl
   ```

   To let Claude Code read rules but not change them, leave out the second line and the backslash.

3. Add this hook to `~/.claude/settings.json`. If the file has `hooks` already, add only the part `SessionStart`:

   ```json
   {
     "hooks": {
       "SessionStart": [
         {
           "matcher": "startup|resume|clear|compact",
           "hooks": [{"type": "command", "command": "rules-management hook --format json"}]
         }
       ]
     }
   }
   ```

4. Start a session in a project, and ask for the rules:

   ```text
   Which rules are in force for this project?
   ```

Claude Code reads `rules:///assembled` and answers with the rules. See [the MCP server](../reference/mcp-server.md) for its tools.
