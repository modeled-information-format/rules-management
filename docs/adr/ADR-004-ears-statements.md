---
title: "Each statement is one EARS sentence"
description: "Rules and preferences are written in the EARS sentence patterns, both with the word shall. The type of the document says whether it is binding."
type: adr
category: architecture
tags:
  - ears
  - wording
status: accepted
created: 2026-12-31
updated: 2026-12-31
author: project owner
project: rules-management
related:
  - ADR-003-ai-rules-ontology.md
---

# ADR-004: Each statement is one EARS sentence

## Status

Accepted

## Context

### Background and Problem Statement

A rule has to be one statement that a person and an assistant read in the same way.

## Decision Drivers

### Primary Decision Drivers

1. **One statement.** IF a statement has more than one "shall", THEN THE server SHALL refuse it.
2. **Same reading.** The condition and the response stand in fixed places.

### Secondary Decision Drivers

1. **Known form.** The owner already uses EARS for requirements.

## Considered Options

### Option 1: EARS with "shall" for both types (chosen)

**Description**: A statement follows an EARS pattern, and the type alone shows whether it is binding.

**Advantages**:

- One form to learn and check

**Disadvantages**:

- A preference sounds binding when it is read alone

**Risk Assessment**:

- **Technical Risk**: Low. A pattern checks the form.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 2: EARS, with "should" for preferences

**Description**: The wording shows the difference as well.

**Advantages**:

- Clear without the heading

**Disadvantages**:

- It is not EARS

**Disqualifying Factor**: The owner chose pure EARS.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 3: RFC 2119 words

**Description**: Must, should, and may give the strength.

**Advantages**:

- Widely known

**Disadvantages**:

- No fixed sentence form

**Disqualifying Factor**: The owner chose EARS.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

The statement of a rule and of a preference follows an EARS pattern with one "shall". The assembled text puts the two under separate headings and says that preferences are not binding.

## Consequences

### Positive

1. A program can check the form of every statement.

### Negative

1. Short rules grow longer: "Never force-push" becomes "The assistant shall not force-push."
2. A pattern cannot tell whether a sentence holds two ideas.

### Neutral

1. The reason for a rule is in the body of its document.

## Decision Outcome

Met when a test shows that a statement without a pattern, and one with two "shall", are refused.

## Related Decisions

- [ADR-003](ADR-003-ai-rules-ontology.md): the field that holds the statement

## Links

- [Design](../specs/rules-management/design.md)
- [Requirements](../specs/rules-management/requirements.md)
- [EARS](https://alistairmavin.com/ears/)

## More Information

- **Date:** 2026-12-31
- **Source:** The owner's decisions on 2026-12-31.
- **Derived:** No strength field is needed.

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
| A statement without a pattern, and one with two "shall", are refused | crates/rules-management-engine/tests/layers.rs | each_broken_document_is_refused_with_its_layer_and_file | Compliant |

**Summary:** After phase 2: the engine does what was decided, and a test fails without it.

**Action Required:** None.
