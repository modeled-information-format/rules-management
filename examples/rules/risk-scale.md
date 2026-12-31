---
id: 9352a112-96fd-4ee8-a81b-f5b03d84832e
type: semantic
created: '2026-12-31T00:00:00Z'
namespace: semantic/risk-scales
title: "Example risk scale"
ontology:
  '@type': OntologyReference
  id: ai-rules
  version: 0.1.0
entity:
  name: "Example risk scale"
  entity_type: risk-scale
  tiers:
    - {id: contained, meaning: "A fault affects only the team that owns the project."}
    - {id: elevated, meaning: "A fault affects customers for a short time."}
    - {id: severe, meaning: "A fault can expose personal data or stop the business."}
---

# Example risk scale

An invented scale that shows the form.
