---
id: 861462f3-a274-52c3-a533-dc993b9620c7
type: semantic
created: '2027-01-01T00:00:00Z'
namespace: semantic/rules
title: 'Use LSP tools when they are available'
ontology:
  '@type': OntologyReference
  id: ai-rules
  version: 0.1.0
entity:
  name: 'Use LSP tools when they are available'
  entity_type: ai-rule
  rule_id: lsp.navigation
  statement: 'When navigating code, the assistant shall follow these steps: use LSP tools when they are available; use text search only when LSP is unavailable, returns an error or does not fit the task; before using LSP, set the working directory to the root of the repository or worktree that holds the code; use one LSP instance per repository or worktree, never one that spans repositories; and for another repository, use a separate session or subagent rooted there, or else say so and use text search.'
  locked: true
  applies_to:
    technologies: [lsp]
---

## Code navigation (LSP)

A language server indexes the folder where it starts, so each index must match one set of files.

- Use LSP tools when they are available. Use text search only when LSP is unavailable, returns an error, or does not fit the task.
- Before using LSP, set the working directory to the root of the repository or worktree that holds the code.
- Use one LSP instance per repository or worktree. Never let one instance span repositories.
- To work in another repository, use a separate session or subagent rooted there. If you cannot, say so and use text search.
