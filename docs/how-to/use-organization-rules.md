---
id: 002e930a-c8ab-450c-a433-2df084693166
type: procedural
created: '2027-01-01T00:00:00Z'
namespace: how-to/rules
title: "How to use the rules of an organization"
description: "Name the OCI artifact of an organization in your own file."
tags:
  - how-to
  - organization
relationships:
  - type: relates-to
    target: /docs/how-to/publish-organization-rules.md
  - type: relates-to
    target: /docs/reference/command-line.md
  - type: relates-to
    target: /docs/reference/rules-errors.md
---

# How to use the rules of an organization

Do this when your organization publishes rules, and you want them in every project.

## Before you start

- You know the repository of the artifact and its digest. The steps use `registry.example/team/rules`.
- `skopeo` is installed.

## Steps

1. Add a table to your own file, `~/.config/rules-management/config.toml`. Put in your repository and digest:

   ```toml
   [[mount]]
   type = "oci"
   source = "registry.example/team/rules@sha256:787adc4a4113a971b4c114e14d2960872252d939f6014331b61f612f02badabf"
   domain = "example-org"
   path = "rules"
   ```

   With several organizations, put the one whose locks count most first.

2. If the registry asks for a sign-in, sign in to a file of its own:

   ```sh
   skopeo login --authfile ~/.config/rules-management/auth.json registry.example
   ```

   Then name the file below the last `[[mount]]` table:

   ```toml
   [registry]
   auth_file = "auth.json"
   ```

3. If the organization signs its artifacts with `cosign`, save its public key next to your file, and add a line to the `[[mount]]` table:

   ```toml
   key = "example-org.pub"
   ```

4. In a project, print the rules:

   ```sh
   rules-management show
   ```

   The rules of the organization have its name. It stands under a heading of its own, and the body of its file follows it:

   ```text
   ### No force-push

   - The assistant shall not force-push. `git.no-force-push`, example-org, locked
   ```

The rules now hold in each project that they fit. To take a new version, change the digest in `source`.

## Without a network

Copy the artifact to a folder while you have a network:

```sh
skopeo copy docker://registry.example/team/rules@sha256:787adc4a4113a971b4c114e14d2960872252d939f6014331b61f612f02badabf oci:"$HOME/example-org"
```

If your table has a `key`, the folder must hold the signature too. Use `cosign` in place of `skopeo`:

```sh
cosign save --dir "$HOME/example-org" registry.example/team/rules@sha256:787adc4a4113a971b4c114e14d2960872252d939f6014331b61f612f02badabf
```

Then name the folder in place of the registry, with the same digest:

```toml
source = "~/example-org@sha256:787adc4a4113a971b4c114e14d2960872252d939f6014331b61f612f02badabf"
```
