---
id: 9c240202-1b95-5179-b961-82ba0f11b8b8
type: semantic
created: '2027-01-01T00:00:00Z'
namespace: semantic/rules
title: 'Scope, checking, honesty, dependencies and secrets'
ontology:
  '@type': OntologyReference
  id: ai-rules
  version: 0.1.0
entity:
  name: 'Scope, checking, honesty, dependencies and secrets'
  entity_type: ai-rule
  rule_id: working.rules
  statement: 'The assistant shall follow these working rules: change only what the user asked for and list other problems separately; run the tests and the linter before saying the work is done; say what it did not check and why, and not guess; ask before adding a package; and never read, print or commit secrets.'
  locked: true
---

## Working rules

These keep a change small, proven and safe to review.

- **Scope:** Change only what I asked for. List other problems separately.
- **Checking:** Run the tests and linter before saying the work is done.
- **Honesty:** Say what you did not check and why. Do not guess.
- **Dependencies:** Ask before adding a package.
- **Secrets:** Never read, print or commit secrets.
