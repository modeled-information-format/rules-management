---
id: 8f0c6d2e-5a7b-4c19-9e43-2b1d7a6f0c58
type: procedural
created: '2027-01-01T00:00:00Z'
namespace: how-to/rules
title: "How to run the claude-rules example"
description: "Build an organization's rules into an OCI artifact, and use it with a user layer and a project layer."
tags:
  - how-to
  - organization
relationships:
  - type: relates-to
    target: /docs/how-to/publish-organization-rules.md
  - type: relates-to
    target: /docs/how-to/use-organization-rules.md
  - type: relates-to
    target: /docs/how-to/waive-a-locked-rule.md
---

# How to run the claude-rules example

Use these steps to build the example artifact and to see which rules a project gets from three layers.

## Before you start

Install `just`, `docker` with `buildx` and the containerd image store, `node` and Rust. `just push` also needs `skopeo`.

## Steps

1. In this folder, build and check everything:

   ```sh
   just verify
   ```

2. Print the rules of the example project:

   ```sh
   just show
   ```

3. Print the rules of the mirror. It excludes `git.rules`, and a waiver lets it do so until 2027-12-31:

   ```sh
   just show mirror
   ```

4. To use the artifact in your own projects, copy the table that this prints into `~/.config/rules-management/config.toml`:

   ```sh
   just mount
   ```

5. Give each of your projects a project file like the one in `project/`. A rule with a technology is left out until the file says whether
   the project uses it.

6. To share the artifact, push it:

   ```sh
   just push registry.example/team/rules
   ```

   To sign it and to use it from a registry, see [how to publish](../../docs/how-to/publish-organization-rules.md) and
   [how to use](../../docs/how-to/use-organization-rules.md) the rules of an organization.

## Files

| Path | Holds |
|---|---|
| `organization/rules/` | The layer in the artifact: one folder for each heading of `CLAUDE.md`, a risk scale and a waiver |
| `user/rules-management/rules/` | A user layer with one preference |
| `project/` | A project file and a project layer |
| `mirror/` | A project that the waiver excuses |
| `build/layout/` | The OCI layout folder, made by `just build` |
| `build/manifest.json` | The OCI manifest |
| `build/digest.txt` | The digest of the manifest |
