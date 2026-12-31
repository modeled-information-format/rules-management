---
id: 376d1115-24ce-40e7-a6de-2d998278912c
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
