---
id: 287fd4ae-813d-4473-85bf-5c9226188727
type: procedural
created: '2027-01-01T00:00:00Z'
namespace: tutorials/rules
title: "Your first rule"
description: "Write one rule, see it in force, and let a project decide about a second one."
tags:
  - tutorial
relationships:
  - type: relates-to
    target: /docs/reference/project-file.md
  - type: relates-to
    target: /docs/reference/command-line.md
---

# Your first rule

In this tutorial, you write a rule, print the text that an assistant gets, and see how a project decides which rules fit. It takes about ten
minutes, and uses a practice project that you can delete afterwards.

You need `rules-management` on your `PATH`. To build it from a copy of this repository, run:

```sh
cargo install --locked --path crates/rules-management
```

## Make a practice project

```sh
mkdir -p ~/rules-practice/.config/rules-management/rules
cd ~/rules-practice
git init -q
```

Print its rules:

```sh
rules-management show
```

If you have no rules yet, the text says:

```text
Set: 0 rules, 0 preferences, 0 undecided. Part 1 of 1.
```

## Write a rule

Create the file `.config/rules-management/rules/docs.plain-words.md`:

```markdown
---
id: 26b2b810-e702-4916-b48c-fa9fac7bf5fb
type: semantic
created: '2027-01-01T00:00:00Z'
namespace: semantic/rules
title: "Plain words"
ontology:
  '@type': OntologyReference
  id: ai-rules
  version: 0.1.0
entity:
  name: "Plain words"
  entity_type: ai-rule
  rule_id: docs.plain-words
  statement: "When writing documentation, the assistant shall use plain words."
---

# Plain words

More people understand plain words.
```

The line `statement` is the rule. It is one sentence with one "shall". Now check it:

```sh
rules-management check --format pretty
```

The command finds no fault. Print the rules again:

```sh
rules-management show
```

Your rule is in the text:

```text
## Rules (binding)

### Plain words

- When writing documentation, the assistant shall use plain words. `docs.plain-words`, project

  More people understand plain words.
```

## Write a rule for some projects only

Create a second file, `.config/rules-management/rules/rust.doc-comments.md`. The new part is `applies_to`:

```markdown
---
id: 6f06937c-1672-4142-bfb6-67c9d6c69045
type: semantic
created: '2027-01-01T00:00:00Z'
namespace: semantic/rules
title: "Doc comments"
ontology:
  '@type': OntologyReference
  id: ai-rules
  version: 0.1.0
entity:
  name: "Doc comments"
  entity_type: ai-rule
  rule_id: rust.doc-comments
  statement: "The assistant shall write a doc comment for each public item."
  applies_to:
    languages: [Rust]
---

# Doc comments

The comments become the reference pages.
```

Run `rules-management show` again. The project has not said which languages it uses, so the rule is listed as undecided:

```text
## Undecided

- `rust.doc-comments` is left out: the project has no languages. `.config/rules-management/config.toml` can set it.
```

## Say what the project is

Create the file `.config/rules-management/config.toml`:

```toml
[project]
languages = ["Rust"]
```

Run `rules-management show` once more. Nothing is undecided, and both rules are in the text. You have written two rules, and your project decides
which of them fit.

## Clean up

```sh
cd ~
rm -r ~/rules-practice
```

Next, [connect Claude Code](../how-to/connect-claude-code.md), so that it reads your rules in each session.
