---
id: 6c7764f0-ec4c-41ec-8704-99267a843fdf
type: semantic
created: '2026-12-31T00:00:00Z'
namespace: reference/errors
title: "Errors: rules-management"
description: "Every type of problem that the commands report."
tags:
  - reference
  - cli
  - errors
relationships:
  - type: relates-to
    target: /docs/reference/command-line.md
---

# Errors

The problems that `rules-management` prints to standard error when a command cannot run. For `record`, the field `exit_code` is always 0, because the commit goes on. The form is RFC 9457: text on a terminal, else JSON. The field `type`
is the address of a section on this page.

## no-home-folder

- **Status:** 500. **Exit code:** 4.
- **Cause:** No folder for the user's rules is known.
- **Fix:** Set `HOME`, or `XDG_CONFIG_HOME` and `XDG_DATA_HOME`, to full paths.

## project-folder-missing

- **Status:** 404. **Exit code:** 4.
- **Cause:** The folder after `--project` is not a folder.
- **Fix:** Name a folder that exists.

## file-unreadable

- **Status:** 500. **Exit code:** 4.
- **Cause:** A file or folder exists and cannot be read.
- **Fix:** Check the path and its permissions.

## user-file-invalid

- **Status:** 400. **Exit code:** 4.
- **Cause:** The user's file is not valid TOML, or has an unknown key or a wrong type.
- **Fix:** Correct the line that the message names.

## organization-layers-invalid

- **Status:** 400. **Exit code:** 4.
- **Cause:** A `[[mount]]` table in the user's file has a missing or wrong value, two tables have one `domain`, there are more than 16 of them, or the program was built
  without the Cargo feature `content-oci`.
- **Fix:** Correct each table that the message names. They are counted from 1.

## artifact-refused

- **Status:** 422. **Exit code:** 4.
- **Cause:** The artifact of an organization layer is not there, differs from its digest, has no valid signature for the `key`, holds no document at its `path`, or
  is too large.
- **Fix:** Correct the `[[mount]]` table, or get the artifact again.

## artifact-not-fetched

- **Status:** 502. **Exit code:** 5.
- **Cause:** `skopeo` is missing or could not fetch the artifact: no network, no right to read it, no signature by the `key`, or a signature policy that refuses it. The
  program keeps nothing that `skopeo` prints.
- **Fix:** Run the same `skopeo copy` by hand to see why. Without a network, copy the artifact to a folder and name that in `source`.

## layer-name-invalid

- **Status:** 400. **Exit code:** 4.
- **Cause:** An organization layer has no name, the name `user` or `project`, or the name of another one.
- **Fix:** Choose another name.

## rules-refused

- **Status:** 422. **Exit code:** 4.
- **Cause:** A document or the project file has a fault. The field `faults` lists each one.
- **Fix:** Correct the files, then run `rules-management check`.

## part-missing

- **Status:** 404. **Exit code:** 2.
- **Cause:** The text has fewer parts than the number after `--part`, or the number is 0.
- **Fix:** Name a part from 1 to the number of parts.

## trunk-reading-off

- **Status:** 400. **Exit code:** 2.
- **Cause:** `--git-trunk-ref` names a trunk, and trunk reading is off.
- **Fix:** Add `--git-trunk`, or leave out `--git-trunk-ref`.

## output-failed

- **Status:** 500. **Exit code:** 5.
- **Cause:** The result could not be written, for example because the disk is full.
- **Fix:** Check that the disk has room and that the target can be written.

## no-project

- **Status:** 400. **Exit code:** 4.
- **Cause:** A tool has to read or write the project, and there is none: the server runs in the home folder, or in a folder that holds the user's own file.
- **Fix:** Start the server in the folder of a project, or name one with `--project`.

## change-refused

- **Status:** 422. **Exit code:** 4.
- **Cause:** A tool was asked for a change that is not valid, that would give the rules a new fault, or that a link leads out of the project. Nothing was written.
- **Fix:** Correct what the message names, then try again.

## file-unwritable

- **Status:** 500. **Exit code:** 5.
- **Cause:** A file of a rule or the project file cannot be written. The old file is still there.
- **Fix:** Check that the disk has room and that you may write there.

## trailer-not-added

- **Status:** 422. **Exit code:** 0, because the commit goes on.
- **Cause:** `record` could not make the trailer: the message is empty or an unchanged template, the project is not in the repository of the commit, an organization layer has no digest, or the audit log cannot be written. `record-commit` reports the last one too.
- **Fix:** Correct what the message names, then amend the commit.

## git-failed

- **Status:** 500. **Exit code:** 5.
- **Cause:** Trunk reading or the trailer is on, and `git` is not installed or reports an error. A file that a partial clone has not fetched is one, because the program does not fetch.
- **Fix:** Correct what Git reports, or use `--no-git-trunk` and `--no-git-trailer`.

## ontology-unusable

- **Status:** 500. **Exit code:** 70.
- **Cause:** The ontology in the program cannot be used. This is a bug.
- **Fix:** Report it.
