---
id: 47cf3853-0df8-4027-8788-2267fcec325d
type: procedural
created: '2027-01-01T00:00:00Z'
namespace: how-to/rules
title: "How to publish the rules of an organization"
description: "Put a folder of rules into an OCI artifact, and push it to a registry."
tags:
  - how-to
  - organization
relationships:
  - type: relates-to
    target: /docs/how-to/use-organization-rules.md
  - type: relates-to
    target: /docs/reference/command-line.md
---

# How to publish the rules of an organization

Do this when several people must get the same rules. The rules go into an OCI artifact, which is pinned by its digest.

## Before you start

- You have a folder `rules` with one document for each rule, such as the files in [`examples/rules`](../../examples/rules).
- `docker` with `buildx`, and `skopeo`, are installed.
- You may push to a registry. The steps use `registry.example/team/rules`.

## Steps

1. Check the rules. This command reads the folder as if it were your own layer, so it also reads your project:

   ```sh
   rm -rf check
   mkdir -p check/rules-management
   cp -R rules check/rules-management/rules
   XDG_DATA_HOME="$PWD/check" rules-management check --format pretty
   ```

2. Next to the folder `rules`, create the file `Dockerfile`:

   ```dockerfile
   FROM scratch
   COPY rules /rules
   ```

3. Build the artifact, and unpack it into a folder:

   ```sh
   docker buildx build --provenance=false --output type=oci,dest=rules.tar .
   rm -rf layout
   mkdir layout
   tar -xf rules.tar -C layout
   ```

4. Push it, and write its digest to a file:

   ```sh
   skopeo copy --digestfile digest.txt oci:layout docker://registry.example/team/rules:1.0.0
   ```

5. Print the digest:

   ```sh
   cat digest.txt
   ```

6. If people must be able to check who published the rules, sign the artifact with `cosign` and your private key. Put in your digest:

   ```sh
   cosign sign --key org.key --new-bundle-format=false --use-signing-config=false --tlog-upload=false \
     registry.example/team/rules@sha256:787adc4a4113a971b4c114e14d2960872252d939f6014331b61f612f02badabf
   ```

Give the people who need the rules the public key, if you signed, and the name of the repository and this digest. They follow
[how to use the rules of an organization](use-organization-rules.md). After each change of a rule, publish again and give them the new digest.
