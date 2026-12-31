---
title: "The rules engine is built before the server, apart from the template"
description: "The engine is a library without template code. The MCP server is generated from the template only when the template can update it."
type: adr
category: architecture
tags:
  - architecture
  - template
status: accepted
created: 2026-12-31
updated: 2026-12-31
author: project owner
project: rules-management
related:
  - ADR-001-hook-points-to-rules-resource.md
---

# ADR-005: The rules engine is built before the server, apart from the template

## Status

Accepted

## Context

### Background and Problem Statement

The server comes from the template `modelcontextprotocol-reference`. A project that is generated before the template can update its crates gets no way to update. That part of the template is not finished.

## Decision Drivers

### Primary Decision Drivers

1. **Updates.** WHEN the template gets a fix, THE server SHALL be able to take it without a merge inside a template crate.
2. **Progress.** The work does not stand still while the template is finished.

### Secondary Decision Drivers

1. **Thin server.** The command line and the server use one engine.

## Considered Options

### Option 1: Engine first (chosen)

**Description**: Build the library and a small program now. Generate the server when the template has its record and check.

**Advantages**:

- The main work starts now
- The server can take updates from its first day

**Disadvantages**:

- There is no server to use until then

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Medium. The server waits for the template.
- **Ecosystem Risk**: Low.

### Option 2: Generate now and again later

**Description**: Start with a server, and move the code to a new one later.

**Advantages**:

- A server sooner

**Disadvantages**:

- The move is made by hand

**Disqualifying Factor**: It does the same work twice.

**Risk Assessment**:

- **Technical Risk**: Medium.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 3: Wait for everything

**Description**: Start when the template is finished.

**Advantages**:

- No work is done twice

**Disadvantages**:

- No progress, and no early test of the delivery

**Disqualifying Factor**: It does not meet the second primary driver.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: High.
- **Ecosystem Risk**: Low.

## Decision

The engine is a Rust workspace in this repository that depends on no crate of the template. The server is generated in phase 4, and the engine moves in.

## Consequences

### Positive

1. A change in the template's interface reaches only the thin server.

### Negative

1. Until phase 4 there is no MCP server.
2. The template has to offer a way to add a project's own resource.

### Neutral

1. The delivery test of phase 1 uses a throwaway project.

## Decision Outcome

Met when `cargo tree` of the engine shows no template crate, and the generated server passes the template's check of its crates.

## Related Decisions

- [ADR-001](ADR-001-hook-points-to-rules-resource.md): what the server has to offer

## Links

- [Design](../specs/rules-management/design.md)
- [Tasks](../specs/rules-management/tasks.md)

## More Information

- **Date:** 2026-12-31
- **Source:** The owner's decision on 2026-12-31.

## Audit

### 2026-12-31

**Status:** Pending

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| Nothing is built yet | None | None | Not assessed |

**Summary:** The decision is recorded before the code.

**Action Required:** Audit when the phase that builds it is done.
