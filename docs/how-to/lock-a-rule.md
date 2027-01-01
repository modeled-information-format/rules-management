---
id: 14102e50-131c-4168-b16b-eaa708a1007b
type: procedural
created: '2027-01-01T00:00:00Z'
namespace: how-to/rules
title: "How to lock a rule"
description: "Keep nearer layers from replacing or excluding a rule."
tags:
  - how-to
  - locks
relationships:
  - type: relates-to
    target: /docs/reference/project-file.md
  - type: relates-to
    target: /docs/adr/ADR-002-nearest-layer-wins-with-locks.md
---

# How to lock a rule

Do this when a rule of your user layer must hold in every project that it fits, whatever the project says. Only a rule can be locked, and not a
preference.

## Before you start

- The rule is a file in `~/.local/share/rules-management/rules`, such as `git.no-force-push.md`.

## Steps

1. In the file, add `locked: true` under `entity`:

   ```yaml
   entity:
     name: "No force-push"
     entity_type: ai-rule
     rule_id: git.no-force-push
     statement: "The assistant shall not force-push."
     locked: true
   ```

2. Check the file:

   ```sh
   rules-management check --format pretty
   ```

3. In a project, print the rules:

   ```sh
   rules-management show
   ```

   The rule has the mark `locked`. It stands under a heading of its own, and the body of its file follows it:

   ```text
   ### No force-push

   - The assistant shall not force-push. `git.no-force-push`, user, locked
   ```

The rule now holds, also if a project has an entry with the same ID or excludes it. To excuse one project, see
[how to waive a locked rule](waive-a-locked-rule.md). For the reasons, see
[ADR-002](../adr/ADR-002-nearest-layer-wins-with-locks.md).
