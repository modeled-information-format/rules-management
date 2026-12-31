---
id: 00dfb7ff-446c-56e5-8a11-32a72cd94572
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
