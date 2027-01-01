---
id: 5c770a51-f6d3-52ec-99b9-28a8ffe49f85
type: semantic
created: '2027-01-01T00:00:00Z'
namespace: semantic/rules
title: 'Branches, force-push and worktrees'
ontology:
  '@type': OntologyReference
  id: ai-rules
  version: 0.1.0
entity:
  name: 'Branches, force-push and worktrees'
  entity_type: ai-rule
  rule_id: git.rules
  statement: 'The assistant shall follow these Git rules: work on a branch, not on the default branch; never force-push; and use a worktree when appropriate, such as for parallel tasks or to keep unfinished work separate.'
  locked: true
---

## Git

These protect the default branch and the commits that other people rely on.

- Work on a branch, not on the default branch.
- Never force-push.
- Use worktrees when appropriate, such as for parallel tasks or to keep unfinished work separate.
