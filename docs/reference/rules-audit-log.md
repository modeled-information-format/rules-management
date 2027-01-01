---
id: a2553fa8-239c-409a-9e46-be2176d9d965
type: semantic
created: '2027-01-01T00:00:00Z'
namespace: reference/logs
title: "Audit log of the trailer"
description: "The records that say which rules are behind the digest in a commit."
tags:
  - reference
  - logs
relationships:
  - type: relates-to
    target: /docs/reference/command-line.md
  - type: relates-to
    target: /docs/specs/rules-management/design.md
---

# Audit log of the trailer

`record` and `record-commit` add lines to this file, so that the digest in [the trailer](command-line.md#the-trailer) of a commit can be traced
to its rules. Each line is one JSON object.

| Property | Value |
|---|---|
| File | `~/.local/state/rules-management/audit.jsonl`, or the one that `--audit-file` names |
| Written | Only if the trailer is switched on |
| Rights | A new file is for its user alone |
| Size | Grows with each commit. Nothing is removed |

The server has [an audit log of its own](logs.md#the-audit-log), for the changes that its tools make.

## The record of a trailer

`record` writes it before the trailer. If it cannot be written, the commit gets no trailer.

| Field | Meaning |
|---|---|
| `record` | `trailer` |
| `at` | The time, in UTC |
| `digest` | The digest of the set, as in the trailer |
| `trailer` | The whole value of the trailer |
| `project` | The folder of the project, or `null` |
| `rules` | Each rule and preference in force: its `id`, its `layer`, and the `digest` of its document |

A commit that is given up after this leaves a record without a second one.

## The record of a commit

`record-commit` writes it after the commit, if its message has a trailer with a digest.

| Field | Meaning |
|---|---|
| `record` | `commit` |
| `at` | The time, in UTC |
| `digest`, `trailer` | As in the commit |
| `commit` | The full ID of the commit |

## The digests

| Digest | Is the SHA-256 of |
|---|---|
| Of a document | The bytes of the file, with each CRLF as LF |
| Of the set | One line for each entry of `rules`, in the order of the IDs: the digest of its document without `sha256:`, two spaces, its layer, `/`, its ID, and LF |

The set holds the entries of every layer that are in force: organization, user and project. It leaves out entries that are undecided, excluded, or
replaced. The digest does not cover the project file, waivers or the risk scale, only the entries that they let through.

## Example

```text
{"record":"trailer","at":"2027-01-01T09:00:00Z","digest":"sha256:5f0c…","trailer":"sha256:5f0c… project@this","project":"/home/ana/work/example-service","rules":[{"id":"rust.no-unwrap","layer":"project","digest":"sha256:9ab1…"}]}
{"record":"commit","at":"2027-01-01T09:00:01Z","digest":"sha256:5f0c…","trailer":"sha256:5f0c… project@this","commit":"1a2b3c4…"}
```

The log holds IDs and no text of a rule. The ID of a personal rule can still say something about its author.
