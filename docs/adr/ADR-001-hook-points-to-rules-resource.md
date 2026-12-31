---
title: "A hook points the assistant to the rules resource"
description: "A session-start hook tells the assistant where the rules are. The assistant reads an MCP resource, which returns the assembled set."
type: adr
category: architecture
tags:
  - mcp
  - hooks
  - delivery
status: accepted
created: 2026-12-31
updated: 2026-12-31
author: project owner
project: rules-management
related:
  - ADR-005-engine-before-server.md
---

# ADR-001: A hook points the assistant to the rules resource

## Status

Accepted

## Context

### Background and Problem Statement

An MCP server answers only when a client asks. Something has to make the assistant ask for the rules when a session starts.

## Decision Drivers

### Primary Decision Drivers

1. **Current rules.** WHEN a session starts, THE assistant SHALL be told where to read the rules as they are now.
2. **No stale copy.** The project holds no generated rules file.

### Secondary Decision Drivers

1. **Size.** Claude Code caps the text of a hook at 10,000 characters.

## Considered Options

### Option 1: Hook and resource (chosen)

**Description**: A command hook prints a short text that names the resource. The assistant reads it.

**Advantages**:

- The text is assembled on each read
- The hook stays small and fast

**Disadvantages**:

- Nothing forces the assistant to read the resource

**Risk Assessment**:

- **Technical Risk**: Medium. It depends on what the assistant does. Phase 1 measures it.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Medium. Each client needs a hook of its own.

### Option 2: Managed rules file

**Description**: The program writes the rules to a file that the client loads by itself.

**Advantages**:

- The client always loads it

**Disadvantages**:

- A generated file goes out of date

**Disqualifying Factor**: The owner chose the resource, which has no copy to go stale.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 3: MCP alone

**Description**: The assistant finds the resource without a hook.

**Advantages**:

- Nothing to install but the server

**Disadvantages**:

- Nothing tells the assistant to look

**Disqualifying Factor**: Nothing points the assistant to the rules.

**Risk Assessment**:

- **Technical Risk**: High. The rules may never be read.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

The command hook states, as a fact, that the rules are in `rules:///assembled` on the server `rules-management`. The resource assembles the set on each read.

## Consequences

### Positive

1. Every read gives the current rules.
2. The hook reads no layer and uses no network.

### Negative

1. The assistant can ignore the pointer.
2. A client without hooks needs another way.

### Neutral

1. Setup and changes are tools, and not part of the read.

## Decision Outcome

Met when the assistant reads the resource in at least 19 of 20 new Claude Code sessions with ordinary requests.

## Related Decisions

- [ADR-005](ADR-005-engine-before-server.md): when the server is built

## Links

- [Design](../specs/rules-management/design.md)
- [Requirements](../specs/rules-management/requirements.md)
- `reports/AI rules ontology evidence.md`

## More Information

- **Date:** 2026-12-31
- **Source:** The owner's decision on 2026-12-31. The wording of the hook is derived from the Claude Code documentation.

## Audit

### 2026-12-31

**Status:** Pending

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| Nothing is built yet | None | None | Not assessed |

**Summary:** The decision is recorded before the code.

**Action Required:** Audit when the phase that builds it is done.

### 2026-12-31

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| 20 of 20 clean sessions read the resource, and so did 10 of 10 with the owner's settings | docs/specs/rules-management/tasks.md | Phase 1 | Compliant |

**Summary:** After phase 1: the hook text is enough to make the assistant read the resource in print mode with Opus 5.6.

**Action Required:** Test again in interactive sessions when the server is built.
