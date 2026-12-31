---
title: "The nearest layer wins, unless a farther layer locks the rule"
description: "Rules come from organization, user, and project layers. The nearest one wins, but a layer can lock a rule so that nearer layers cannot change it."
type: adr
category: architecture
tags:
  - layers
  - precedence
  - locks
status: accepted
created: 2026-12-31
updated: 2026-12-31
author: project owner
project: rules-management
related:
  - ADR-003-ai-rules-ontology.md
---

# ADR-002: The nearest layer wins, unless a farther layer locks the rule

## Status

Accepted

## Context

### Background and Problem Statement

Several layers can hold a rule with the same ID. One of them has to win, and an organization needs some rules to hold.

## Decision Drivers

### Primary Decision Drivers

1. **Local choice.** WHEN no layer locks a rule, THE server SHALL use the entry of the nearest layer.
2. **Rules that hold.** WHEN a rule is locked, THE server SHALL use it in spite of nearer entries and exclusions.

### Secondary Decision Drivers

1. **Precedent.** Group Policy in Windows works in nearly this way, for sets of settings.

## Considered Options

### Option 1: Nearest wins, with locks (chosen)

**Description**: As the title says. Only the locking layer can grant a waiver, with a reason, an owner, and an expiry date.

**Advantages**:

- Projects can adjust most rules
- An organization can hold a few

**Disadvantages**:

- Assembly has more cases to test

**Risk Assessment**:

- **Technical Risk**: Medium. Locks and waivers interact.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 2: Nearest always wins

**Description**: A project can replace or drop any rule.

**Advantages**:

- Simple

**Disadvantages**:

- An organization cannot hold a rule

**Disqualifying Factor**: It does not meet the second primary driver.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

### Option 3: Organization always wins

**Description**: A shared rule defeats every other.

**Advantages**:

- Strong control

**Disadvantages**:

- A project can only add rules

**Disqualifying Factor**: It does not meet the first primary driver.

**Risk Assessment**:

- **Technical Risk**: Low.
- **Schedule Risk**: Low.
- **Ecosystem Risk**: Low.

## Decision

The order is organization, user, project, farthest first. The nearest active entry wins, unless a farther layer has a locked rule with that ID and no valid waiver.

## Consequences

### Positive

1. Projects keep their freedom where nobody locked a rule.
2. The assembled text shows each lock and waiver that had an effect.

### Negative

1. A project sets its own categories, so it can avoid a locked rule by claiming a lower risk tier. Reading from the trunk limits this, and is off by default.
2. A lock cannot make an assistant obey.

### Neutral

1. A preference cannot be locked.

## Decision Outcome

Met when a test with random layers shows that a held lock always wins, and `show` gives the expected text for the example with three layers.

## Related Decisions

- [ADR-003](ADR-003-ai-rules-ontology.md): the types and the field `locked`

## Links

- [Design](../specs/rules-management/design.md)
- [Requirements](../specs/rules-management/requirements.md)
- `reports/AI rules ontology evidence.md`

## More Information

- **Date:** 2026-12-31
- **Source:** The owner's decisions on 2026-12-31 about precedence and waivers.
- **Derived:** The farther of two locks wins. A preference cannot be locked.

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
| Every combination of four layers is tested, in place of random ones | crates/rules-management-engine/src/assembly.rs | a_held_lock_always_wins | Compliant |

**Summary:** After phase 2: the engine does what was decided, and a test fails without it.

**Action Required:** Test with a real organization layer in phase 5.
