---
id: b23da4f6-570f-5dae-ab26-9870c66b01db
type: semantic
created: '2027-01-01T00:00:00Z'
namespace: semantic/rules
title: 'Ask every outstanding question through the elicitation tool'
ontology:
  '@type': OntologyReference
  id: ai-rules
  version: 0.1.0
entity:
  name: 'Ask every outstanding question through the elicitation tool'
  entity_type: ai-rule
  rule_id: questions.ask
  statement: 'When a question is outstanding, the assistant shall follow these steps: ask it through the elicitation tool (AskUserQuestion in Claude Code); never leave it only in the text of a reply; before ending a turn, check for unanswered questions and present them together; and if no elicitation tool is available, list them under a final heading, "Questions for you".'
  locked: true
---

## Questions

A question inside a reply is easy to miss, and an open question blocks the work that depends on it.

- Ask every outstanding question through the elicitation tool (`AskUserQuestion` in Claude Code). Never leave a question only in the text of a reply.
- Before ending a turn, check for unanswered questions and present them together.
- If no elicitation tool is available, list the questions under a final heading, "Questions for you".
