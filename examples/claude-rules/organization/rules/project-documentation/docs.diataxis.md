---
id: f022449e-028f-590b-a22d-9047dc18079f
type: semantic
created: '2027-01-01T00:00:00Z'
namespace: semantic/rules
title: 'Follow the Diátaxis framework'
ontology:
  '@type': OntologyReference
  id: ai-rules
  version: 0.1.0
entity:
  name: 'Follow the Diátaxis framework'
  entity_type: ai-rule
  rule_id: docs.diataxis
  statement: 'When writing project documentation, the assistant shall follow the Diátaxis framework by giving each page one type, which is a tutorial that teaches a beginner through a guided exercise, a how-to guide that gives the steps to complete a specific task, a reference that states the facts such as options, commands and APIs, or an explanation that gives background and reasons, and by splitting mixed content into linked pages.'
  locked: true
  applies_to:
    technologies: [diataxis]
---

## Project documentation

Readers find a page by what they need to do.

- Follow the [Diátaxis](https://diataxis.fr) framework. Give each page one type:
  - **Tutorial:** teaches a beginner through a guided exercise.
  - **How-to guide:** gives the steps to complete a specific task.
  - **Reference:** states the facts, such as options, commands and APIs.
  - **Explanation:** gives background and reasons.
- Do not mix types on one page. Split the content and link the pages.
