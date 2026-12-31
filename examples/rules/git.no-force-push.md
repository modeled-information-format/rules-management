---
id: 5edbd2c6-f881-4d36-bb94-e8e70e741009
type: semantic
created: '2026-12-31T00:00:00Z'
namespace: semantic/rules
title: "No force-push"
ontology:
  '@type': OntologyReference
  id: ai-rules
  version: 0.1.0
entity:
  name: "No force-push"
  entity_type: ai-rule
  rule_id: git.no-force-push
  statement: "The assistant shall not force-push."
  locked: true
---

# No force-push

A force-push can erase commits that other people rely on.
