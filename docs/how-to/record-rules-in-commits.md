---
id: 434a29f3-555b-44a0-ba4b-12e3758ce421
type: procedural
created: '2026-12-31T00:00:00Z'
modified: '2026-12-31T00:00:00Z'
namespace: how-to/git
title: "How to record in each commit which rules were in force"
description: "Switch on the trailer, add a Git hook, and read the rules of an old commit again."
tags:
  - how-to
  - git
relationships:
  - type: relates-to
    target: /docs/reference/command-line.md
  - type: relates-to
    target: /docs/specs/rules-management/design.md
---

# How to record in each commit which rules were in force

Do this when you want to find out later which rules an assistant had for a commit. Each commit message gets a line such as
`AI-Rules: project@this`.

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

4. Make a new file executable:

   ```sh
   chmod +x "$(git rev-parse --git-path hooks)/commit-msg"
   ```

5. Make a commit, then print its trailer:

   ```sh
   git log -1 --format='%(trailers:key=AI-Rules)'
   ```

   The output names the project's rules:

   ```text
   AI-Rules: project@this
   ```

6. For a commit that GitHub made with a squash merge, search the text instead:

   ```sh
   git log -1 --format=%B 1a2b3c4 | grep '^AI-Rules:' | sort -u
   ```

   If it prints nothing, the repository's settings left the text out. See
   [the trailer after a merge on GitHub](../reference/command-line.md#after-a-merge-on-github).

7. To read the rules of an old commit again, list its files. For `project@this`, use the ID of the commit that has the trailer. For
   `project@` and an ID, use that ID:

   ```sh
   git ls-tree -r --name-only 1a2b3c4 -- .config/rules-management
   git show 1a2b3c4:.config/rules-management/config.toml
   ```

Each new commit now points to its rules. See [the trailer](../reference/command-line.md#the-trailer) for every value, and for the
commits that get none.
