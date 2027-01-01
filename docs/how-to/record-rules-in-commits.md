---
id: 434a29f3-555b-44a0-ba4b-12e3758ce421
type: procedural
created: '2026-12-31T00:00:00Z'
modified: '2027-01-01T00:00:00Z'
namespace: how-to/git
title: "How to record in each commit which rules were in force"
description: "Switch on the trailer, add two Git hooks, and read the rules of an old commit again."
tags:
  - how-to
  - git
relationships:
  - type: relates-to
    target: /docs/reference/command-line.md
  - type: relates-to
    target: /docs/reference/rules-audit-log.md
  - type: relates-to
    target: /docs/specs/rules-management/design.md
---

# How to record in each commit which rules were in force

Do this when you want to find out later which rules an assistant had for a commit. Each commit message gets a line with a digest of the
rules, and a log on your computer says which rules are behind each digest.

## Before you start

- `rules-management` is on your `PATH`.
- `rules-management check` reports no faults in the project.

## Steps

1. Switch the trailer on in your own file, `~/.config/rules-management/config.toml`:

   ```toml
   [git]
   trailer = true
   ```

2. In the repository, find the folder for its hooks:

   ```sh
   git rev-parse --git-path hooks
   ```

   If the folder is outside the repository, the hook runs for every repository that uses that folder.

3. In that folder, create the file `commit-msg`. If it exists already, add only the last line:

   ```sh
   #!/bin/sh
   rules-management record "$1" || :
   ```

   If the project is a folder inside the repository, such as `services/api`, name it:

   ```sh
   rules-management record --project services/api "$1" || :
   ```

4. In the same folder, create the file `post-commit`, or add only the last line:

   ```sh
   #!/bin/sh
   rules-management record-commit || :
   ```

   Git runs `post-merge` and not `post-commit` after a merge without conflicts. To log those too, create `post-merge` with the same content.

5. Make the new files executable. Add `post-merge` if you made it:

   ```sh
   (cd "$(git rev-parse --git-path hooks)" && chmod +x commit-msg post-commit)
   ```

6. In the repository, make a commit, then print its trailer:

   ```sh
   git log -1 --format='%(trailers:key=AI-Rules)'
   ```

   The output has the digest of all rules, and names the project's rules. The digest is shortened here:

   ```text
   AI-Rules: sha256:5f0c… project@this
   ```

7. To list the rules behind a commit, search the log for its digest:

   ```sh
   grep 'sha256:5f0c' ~/.local/state/rules-management/audit.jsonl
   ```

   The record `trailer` has the rules, and the record `commit` has the ID of the commit.

8. For a commit that GitHub made with a squash merge, search the text instead:

   ```sh
   git log -1 --format=%B 1a2b3c4 | grep '^AI-Rules:' | sort -u
   ```

   If it prints nothing, the repository's settings left the text out. See
   [the trailer after a merge on GitHub](../reference/command-line.md#after-a-merge-on-github).

9. To read the text of the project's rules of an old commit again, list its files. For `project@this`, use the ID of the commit that has the trailer. For
   `project@` and an ID, use that ID:

   ```sh
   git ls-tree -r --name-only 1a2b3c4 -- .config/rules-management
   git show 1a2b3c4:.config/rules-management/config.toml
   ```

Each new commit now points to its rules. See [the audit log](../reference/rules-audit-log.md) for its fields, and [the trailer](../reference/command-line.md#the-trailer) for every value, and for the
commits that get none.
