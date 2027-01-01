---
id: eecbf666-df57-59b4-88c8-fb0f418fa82b
type: semantic
created: '2027-01-01T00:00:00Z'
namespace: semantic/rules
title: 'Use the MIF skills, resources and tools for all relevant documents'
ontology:
  '@type': OntologyReference
  id: ai-rules
  version: 0.1.0
entity:
  name: 'Use the MIF skills, resources and tools for all relevant documents'
  entity_type: ai-rule
  rule_id: mif.use-mif-mcp
  statement: 'When working on a relevant document, the assistant shall use the MIF skills, resources and tools through mif-mcp, or, if mif-mcp is not available, say so and not imitate the format by hand.'
  locked: true
  applies_to:
    technologies: [mif]
---

## MIF (Modeled Information Format)

The tools check the format, and an unchecked imitation can be wrong without notice.

- Use the MIF skills, resources and tools, through `mif-mcp`, for all relevant documents.
- If `mif-mcp` is not available, say so. Do not imitate the format by hand.
