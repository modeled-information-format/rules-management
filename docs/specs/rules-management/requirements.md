---
id: 90f90c7a-9ebb-436b-91b3-cb64c96fa753
type: semantic
created: '2026-12-31T00:00:00Z'
namespace: specs/rules-management
title: "Requirements: rules management"
description: "What the rules management server must do."
tags:
  - specs
  - mcp
  - ai-rules
relationships:
  - type: relates-to
    target: /docs/specs/rules-management/design tasks.md
---

# Requirements: rules management

A Model Context Protocol (MCP) server keeps rules and preferences for AI assistants, each one statement in one
MIF document. It picks those that fit a project, combines them from layers, and serves one assembled set.

Status: **accepted by the owner on 2026-12-31**. The [design](design.md) says how each requirement is met, and holds the
decision log. A *rule* is binding. A *preference* is not. An *entry* is either one.

## 1. Rule documents

*As an author, I want each document to hold one statement, so that it can be selected, replaced or removed alone.*

- 1.1 THE server SHALL accept four document types of the ontology `ai-rules`: `ai-rule`, `ai-preference`,
  `ai-rule-waiver` and `risk-scale`.
- 1.2 WHEN a document is loaded, THE server SHALL check it against MIF and, strictly, against the ontology.
- 1.3 IF a statement does not follow an EARS sentence pattern, or has more than one "shall", THEN THE server SHALL
  refuse the document.
- 1.4 IF a document is refused, THEN THE server SHALL name its layer, its file and each fault, and SHALL NOT serve
  an assembled set without it.
- 1.5 IF one layer has two active entries with one `rule_id`, THEN THE server SHALL refuse the layer and name both files.
- 1.6 WHEN the status of an entry is not `active`, THE server SHALL NOT use the entry.

## 2. Layers

*As a member of an organization, I want shared rules with my own on top, so that I repeat nothing.*

- 2.1 THE server SHALL read layers in this order, farthest first: each organization layer, the user, the project.
- 2.2 THE server SHALL read an organization layer from an OCI artifact, named in the form of the template's feature
  `content-oci` and pinned by digest.
- 2.3 THE server SHALL take the list of organization layers only from the user's file. IF a
  project file names one, THEN THE server SHALL refuse the file.
- 2.4 WHEN several layers have an active entry with one `rule_id`, THE server SHALL use only the nearest, unless 3.1 applies.
- 2.5 WHEN the project file excludes a `rule_id`, THE server SHALL leave that entry out, unless 3.1 applies.
- 2.6 WHERE trunk reading is on, WHEN the project is a Git repository whose trunk has a project file, THE server SHALL read the project file and
  the project layer from the trunk, on every branch and in every worktree.
- 2.7 THE trunk SHALL be the branch that `origin/HEAD` names, unless the command line or the user's file names another. IF a project
  file names one, THEN THE server SHALL refuse the file.
- 2.8 WHERE trunk reading is on, IF there is no trunk to read, or it has no project file, THEN THE server SHALL use the files in the working folder, and the
  assembled set SHALL say so and why.
- 2.9 WHERE trunk reading is on, WHEN the files in the working folder differ from the trunk, THE assembled set SHALL list each entry and category that would
  change as pending, and SHALL NOT apply it.
- 2.10 THE server SHALL NOT fetch. WHERE trunk reading is on, THE assembled set SHALL name the trunk's commit and its date.
- 2.11 THE program SHALL have one switch for trunk reading and one for the trailer. Each SHALL be off by default, and each SHALL work
  without the other.
- 2.12 THE program SHALL take both switches only from the command line and the user's file, and the command line SHALL win. IF a project
  file sets one, THEN THE program SHALL refuse the file.
- 2.13 WHERE trunk reading is off, THE server SHALL use the files in the working folder.
- 2.14 WHERE both switches are off, THE program SHALL NOT run `git`.

## 3. Locks and waivers

*As the owner of a layer, I want to lock a rule, so that a project cannot quietly drop it.*

- 3.1 WHEN a rule is locked, THE server SHALL use it in place of every entry of a nearer layer with its `rule_id`, and
  in spite of an exclusion.
- 3.2 WHEN two layers lock one `rule_id`, THE server SHALL use the rule of the farther layer.
- 3.3 WHEN a lock defeats an entry or an exclusion, THE assembled set SHALL say so.
- 3.4 WHEN the layer that locked a rule has a waiver for the rule and the project, and the waiver has not expired, THE
  server SHALL treat the rule as not locked for that project.
- 3.5 IF a waiver comes from another layer than the lock, THEN THE server SHALL ignore it and report it.
- 3.6 THE assembled set SHALL list each waiver in use, with its reason, owner and last day.

## 4. Categories and matching

*As a developer, I want only the rules that concern my project, so that the assistant reads no others.*

- 4.1 THE project file SHALL hold languages, technologies, forms of software, domains, one risk tier, and any other
  category that its owner names.
- 4.2 WHEN an entry names several categories, THE server SHALL select it only if each of them matches.
- 4.3 WHEN an entry lists several values in a category, THE server SHALL count one shared value as a match.
- 4.4 WHEN an entry names no category, THE server SHALL select it for every project.
- 4.5 IF an entry names a category that the project has not set, and no other category rules it out, THEN THE server
  SHALL leave it out and list it as undecided, with the category that is missing.
- 4.6 WHEN the project sets a category to an empty list, THE server SHALL treat it as set, with no match.
- 4.7 IF a language is not a GitHub Linguist name, or a risk tier is not in the risk scale, THEN THE server SHALL refuse
  the document or the project file that names it.
- 4.8 IF two layers have different risk scales, THEN THE server SHALL refuse to assemble and name both.

## 5. The assembled set

*As a user, I want each session to start with the current rules, so that no copy goes out of date.*

- 5.1 THE server SHALL offer the resource `rules:///assembled`, a Markdown text.
- 5.2 WHEN the resource is read, THE server SHALL assemble it again from the layers and the project file.
- 5.3 THE text SHALL hold rules and preferences under separate headings, and SHALL say that preferences are not binding.
- 5.4 THE text SHALL give the `rule_id`, the statement and the layer of each entry under a heading of its own, one level below
  the heading of its section, and below them the body of its document. The heading SHALL be the one that opens the body, or
  else the `rule_id`. A heading in the rest of a body SHALL stand below the level of the entry, and no line of a body SHALL
  start at the left margin.
- 5.5 WHEN nothing changed, THE server SHALL give the same bytes, in the order of `rule_id`.
- 5.6 WHEN the text is longer than 25,000 characters, THE server SHALL serve it in parts. Each part SHALL say how many
  there are and name the next.
- 5.7 THE server SHALL assemble 1,000 documents that are already on disk in less than one second.

## 6. Setup and changes

*As a user, I want to be asked for what is missing, so that I need not know every category.*

- 6.1 WHEN `rules_configure_project` is called, THE tool SHALL ask through MCP elicitation for each category that would
  settle an undecided entry.
- 6.2 THE questions SHALL offer the values that the loaded entries use, and the tiers of the risk scale with their meanings.
- 6.3 WHEN the user accepts, THE tool SHALL write the project file and keep its comments and other keys.
- 6.4 IF the user declines or cancels, THEN THE tool SHALL write nothing.
- 6.5 WHEN `rules_save_entry` is called, THE tool SHALL show the entry to the user, and write it to the user or project
  layer only after a yes.
- 6.6 THE server SHALL never write to an organization layer.
- 6.7 WHILE the server runs without `--allow-writes`, THE server SHALL NOT list a tool that writes.
- 6.8 WHEN `rules_find_entries` is called, THE tool SHALL say for each entry that fits the request whether it is used, and if not, why.
- 6.9 WHERE trunk reading is on, WHEN a tool has changed a project file or entry that the trunk decides, THE tool SHALL say that the change takes effect after it is
  merged and fetched.

## 7. Session start

*As a user, I want the assistant told where the rules are, so that I need not remember to ask.*

- 7.1 WHEN a session starts, resumes, is cleared or is compacted, THE command `hook` SHALL print a text that names the
  resource and the server.
- 7.2 THE text SHALL state facts, SHALL NOT give orders, and SHALL stay under 1,000 characters.
- 7.3 THE command SHALL read no layer and use no network.

## 8. Command line

- 8.1 WHEN `check` runs, THE program SHALL check every layer and the project file, print every fault, and end with an
  exit code other than 0 if there is one.
- 8.2 WHEN `show` runs, THE program SHALL print the text that `rules:///assembled` serves.
- 8.3 WHEN `show --working` runs, THE program SHALL print the text as it would be with the files in the working folder.

## 9. A record for each commit (optional, later)

*As an owner, I want to know which rules were in force for a commit, so that I can study whether they help.*

- 9.1 WHERE the trailer is on, WHEN `record` runs while a commit is made, THE program SHALL add one trailer, `AI-Rules:`, to the
  commit message, which identifies the rules that were in force and points to them.
- 9.2 THE trailer SHALL name the project's rules as `project@` with one of these: the full ID of the trunk's commit, if they were read
  from the trunk; `this`, if they are the same as in the commit being made; `modified`, if they are not; `none`, if there are none.
- 9.3 WHERE the trailer is off, WHEN `record` runs, THE program SHALL change nothing and end without an error.
- 9.4 IF the trailer cannot be made, THEN THE program SHALL say so, leave the message as it is, and let the commit go on.
- 9.5 WHEN the message has the trailer already, THE program SHALL replace it and not add a second one.
- 9.6 THE trailer SHALL name each organization layer with the digest of its artifact.
- 9.7 WHEN the assembled set has an entry of the user layer, THE trailer SHALL have the mark `+personal`, and SHALL hold nothing else
  about that layer than its part in the digest of 9.8.
- 9.8 THE trailer SHALL start with one SHA-256 digest of all entries in force, from the organization, user and project layers.
- 9.9 WHEN the trailer is set, THE program SHALL first add a record to the audit log with the digest, the trailer, and the ID, the layer and the
  digest of the document of each entry in force. IF the record cannot be written, THEN THE program SHALL set no trailer.
- 9.10 WHERE the trailer is on, WHEN `record-commit` runs after a commit with a digest in its trailer, THE program SHALL add a record with the full
  ID of the commit and its trailer.
- 9.11 THE audit log SHALL hold no statement and no other text of an entry.

## Out of scope for the first version

- Making a model obey a rule. A lock decides what is in the text, not what a model does.
- HTTP, and one server for several projects.
- Selecting rules by file path. The set is assembled once for the project.
- Severity, "this tier or higher", and publishing the ontology in the MIF corpus.
