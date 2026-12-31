---
id: d18a9c44-7a6e-478f-acf8-ba5c88a67df1
type: semantic
created: '2026-12-31T00:00:00Z'
namespace: semantic/rules
title: "No unwrap in Rust services"
ontology:
  '@type': OntologyReference
  id: ai-rules
  version: 0.1.0
entity:
  name: "No unwrap in Rust services"
  entity_type: ai-rule
  rule_id: rust.no-unwrap
  statement: "When writing Rust code outside tests, the assistant shall handle each error without unwrap."
  applies_to:
    languages: [Rust]
    forms: [standalone/backend]
    risk_tiers: [elevated, severe]
---

# No unwrap in Rust services

A panic ends the request, and in some builds the whole service.
