---
id: f7a8c96a-5a5e-486c-8d63-729e057959ea
type: procedural
created: '2027-01-01T00:00:00Z'
namespace: how-to/rules
title: "How to waive a locked rule"
description: "Excuse one project from a locked rule until a day that you choose."
tags:
  - how-to
  - waivers
relationships:
  - type: relates-to
    target: /docs/reference/project-file.md
  - type: relates-to
    target: /docs/how-to/lock-a-rule.md
---

# How to waive a locked rule

Do this when one project has a good reason not to follow a locked rule for some time.

## Before you start

- You can write to the layer that locked the rule. A waiver in another layer is ignored and reported.

## Steps

1. Give the project an ID in its [project file](../reference/project-file.md), `.config/rules-management/config.toml`:

   ```toml
   [project]
   id = "example-mirror"
   ```

2. Make a new ID for the waiver:

   ```sh
   uuidgen | tr 'A-Z' 'a-z'
   ```

3. In the layer that locked the rule, such as `~/.local/share/rules-management/rules`, create the file `waiver.git.no-force-push.md`. Use your
   own ID, rule, project, reason, owner and last day:

   ```markdown
   ---
   id: 22d093e3-9996-464b-ae21-335e40457d48
   type: semantic
   created: '2026-12-31T00:00:00Z'
   namespace: semantic/rule-waivers
   title: "Force-push waiver for the mirror"
   ontology:
     '@type': OntologyReference
     id: ai-rules
     version: 0.1.0
   entity:
     name: "Force-push waiver for the mirror"
     entity_type: ai-rule-waiver
     rule_id: git.no-force-push
     projects: [example-mirror]
     reason: "The mirror copies a rewritten upstream history."
     owner: {role: "Platform lead"}
     expiration_date: "2027-03-31"
   ---

   # Force-push waiver for the mirror

   The mirror rewrites its history by design.
   ```

4. Check the files:

   ```sh
   rules-management check --format pretty
   ```

5. Print the rules in the project:

   ```sh
   rules-management show
   ```

   The text lists the waiver with its reason, its owner and its last day.

For this project, the lock no longer holds, so the nearest layer decides about the rule. To leave the rule out, add its ID to `rules.exclude` in the
project file. After the last day, the lock holds again.
