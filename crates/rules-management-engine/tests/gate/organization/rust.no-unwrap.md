---
id: ec5acc94-a45a-5d99-bd13-08e98525ce5f
type: semantic
created: '2026-12-31T00:00:00Z'
namespace: semantic/rules
title: "No unwrap"
ontology:
  '@type': OntologyReference
  id: ai-rules
  version: 0.1.0
entity:
  name: "No unwrap"
  entity_type: ai-rule
  rule_id: rust.no-unwrap
  statement: "When writing Rust code, the assistant shall handle each error without unwrap."
  applies_to:
    languages: [Rust]
    risk_tiers: [elevated, severe]
---

# No unwrap

An invented example.
