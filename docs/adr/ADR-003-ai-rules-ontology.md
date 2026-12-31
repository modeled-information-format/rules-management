---
title: "A new MIF ontology holds rules and preferences"
description: "A new ontology, ai-rules, defines rules, preferences, waivers, and risk scales. No published MIF type fits an instruction to an AI assistant."
type: adr
category: architecture
tags:
  - mif
  - ontology
status: accepted
created: 2026-12-31
updated: 2026-12-31
author: project owner
project: rules-management
related:
  - ADR-004-ears-statements.md
  - ADR-002-nearest-layer-wins-with-locks.md
---

# ADR-003: A new MIF ontology holds rules and preferences

## Status

Accepted

## Context

### Background and Problem Statement

Each rule is one MIF document with categories that select it. A misspelled category would leave a rule out without notice, so documents need a strict check. None of the 30 published ontologies defines an instruction to an AI assistant.

## Decision Drivers

### Primary Decision Drivers

1. **Strict check.** IF a document has an unknown field or category, THEN THE server SHALL refuse it.
2. **Evidence.** Each part names its source, or is labelled as a proposal.

### Secondary Decision Drivers

1. **Small.** It brings in no types that it does not need.

## Considered Options

### Option 1: New ontology (chosen)

**Description**: `ai-rules` extends `mif-base` and `shared-traits`, and has four types.

**Advantages**:

- Every field is checked
- Categories have a place

**Disadvantages**:

- One more ontology to maintain

**Risk Assessment**:

- **Technical Risk**: Low. `mif-cli ontology check --strict` refuses the broken examples.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Medium. Some parts have no precedent.

### Option 2: Reuse the type `policy`

**Description**: Rules are policies from `engineering-base`, with categories in tags.

**Advantages**:

- Nothing new to define

**Disadvantages**:

- It has no field for the statement
- Tags are not checked

**Disqualifying Factor**: A misspelled category goes unnoticed.

**Risk Assessment**:

- **Technical Risk**: Medium.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 3: Plain MIF with tags

**Description**: No ontology.

**Advantages**:

- Fastest to write

**Disadvantages**:

- No check of categories at all

**Disqualifying Factor**: It does not meet the first primary driver.

**Risk Assessment**:

- **Technical Risk**: High.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

The file `ontologies/ai-rules.ontology.yaml` defines `ai-rule`, `ai-preference`, `ai-rule-waiver`, and `risk-scale`. It stays in this project for now.

## Consequences

### Positive

1. A misspelled field or category is an error.
2. A preference with a lock is an error.

### Negative

1. Selecting rules by form, domain, and risk tier is this project's own proposal.
2. The program has to carry the parent ontologies, because `mif-rs` has none.

### Neutral

1. It can move to the published corpus later.

## Decision Outcome

Met when the example documents pass `mif-cli ontology check --strict`, and each broken one is refused.

## Related Decisions

- [ADR-004](ADR-004-ears-statements.md): the form of a statement
- [ADR-002](ADR-002-nearest-layer-wins-with-locks.md): what a lock does

## Links

- [Design](../specs/rules-management/design.md)
- `reports/AI rules ontology evidence.md`
- [The ontology](../../ontologies/ai-rules.ontology.yaml)

## More Information

- **Date:** 2026-12-31
- **Source:** The owner's decisions on 2026-12-31: a new ontology, two types, readable IDs, two fields for purpose, and risk tiers set by each organization.
- **Derived:** Both types are semantic, and there is no strength field.

## Audit

### 2026-12-31

**Status:** Pending

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| Nothing is built yet | None | None | Not assessed |

**Summary:** The decision is recorded before the code.

**Action Required:** Audit when the phase that builds it is done.

### 2026-12-31, after phase 2

**Status:** Compliant

**Findings:**

| Finding | Files | Anchor | Assessment |
|---|---|---|---|
| The examples pass the strict check, and each broken document is refused | crates/rules-management-engine/tests/layers.rs | each_broken_document_is_refused_with_its_layer_and_file | Compliant |

**Summary:** The engine does what was decided, and a test fails without it.

**Action Required:** None.
