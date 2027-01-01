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
- **Cause:** A file or folder exists and cannot be read, or an organization layer's folder is missing.
- **Fix:** Check the path and its permissions.

## user-file-invalid

- **Status:** 400. **Exit code:** 4.
- **Cause:** The user's file is not valid TOML, or has an unknown key or a wrong type.
- **Fix:** Correct the line that the message names.

## organization-layers-unavailable

- **Status:** 501. **Exit code:** 4.
- **Cause:** The user's file has `layers`. This version cannot read them.
- **Fix:** Remove `layers` until a version can read them.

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

## usage-invalid

**The command line has a mistake.** An option is unknown, has a wrong value, or needs another option.

| Status | Exit code | What to do |
|---|---|---|
| 400 | 2 | correct the option; `--help` after the command lists them all |

## files-shared

**Two logs share a file.** The log and the audit log lead to the same file, pipe, or device.
Without `--log-file`, the log goes to standard error.

| Status | Exit code | What to do |
|---|---|---|
| 400 | 2 | give --log-file and --audit-file different files |

## output-shared

**A log would go to standard output.** Over standard input and output, the messages to the client go there. Without
`--log-file`, the log goes to standard error, so this also happens when that leads to the same place, as after `2>&1`. In a
terminal, both may go to the screen.

| Status | Exit code | What to do |
|---|---|---|
| 400 | 2 | give --log-file or --audit-file a file of its own |

## file-unusable

**A file cannot be used.** The file for the log or the audit log cannot be opened.

| Status | Exit code | What to do |
|---|---|---|
| 400 | 4 | check that the folder exists and that this user may write to the file |

## key-invalid

**The key cannot be used.** The file that `--state-key-file` names cannot be read, or the key in it has fewer
than 32 bytes.

| Status | Exit code | What to do |
|---|---|---|
| 400 | 4 | make a new one, for example with `openssl rand -hex 32` |

## content-invalid

**Some of the content cannot be served.** The message names every bad file in the content folder, with
the reason. If the reason is about the folder itself, `--skip-bad-content` does not help.

For a mount, the message names the domain, each bad file by its path in the artifact, and the reason. One start
names the bad files of the content folder and of every mount.

| Status | Exit code | What to do |
|---|---|---|
| 400 | 4 | correct each file, or add --skip-bad-content to start without them |

## mount-invalid

**A mount cannot be used.** The message names every mount that breaks a rule, counted from 1, with what is
wrong: a source without a `sha256` digest, an unknown key, a key given twice, an unknown `type` or `kind`, a
domain that breaks the rule or that two mounts share, a `path` that has `..` or that the artifact does not
hold, or more mounts than the limit. The mounts of `--mount` or of the variable are counted first, and then
those of the file.

A fault of the file of mounts names its line and what kind of fault it is. It repeats no value and no name of
the file.

| Status | Exit code | What to do |
|---|---|---|
| 400 | 2 | correct each mount; the reference page of mounts lists the keys and the rules |

## artifact-invalid

**An artifact cannot be loaded.** The message names the domain of each such mount, with the reason: the layout
has no manifest with the digest, a file of it does not match its digest, a layer cannot be read, or the
artifact holds more than a limit allows. For a mount of a registry, the reason can be that skopeo cannot be
started, ended with an error, took too long, or wrote too much. For a mount with a key, the reason can also be that the key cannot be
used, or that the artifact has no valid signature under it.

| Status | Exit code | What to do |
|---|---|---|
| 400 | 4 | name the digest that the layout lists, build the artifact again, or raise a limit; --skip-bad-content does not help |

## content-clash

**Two sources give one name.** A mount gives a resource, a prompt, or a skill that the content folder or another
part of the server gives too. The message names it. A mount puts its domain into each URI and each name, so a
file in the content folder clashes only when its path or its name starts with that domain.

| Status | Exit code | What to do |
|---|---|---|
| 400 | 2 | give the mount another domain, or rename the file in the content folder |

## runtime-mounts-refused

**Mounting at run time cannot be turned on.** The option `--allow-runtime-mounts` is given, and something that it
needs is missing. The message says what: no `--runtime-source` names a source that a client may mount from, a
source names nothing, has `..` in it, or is not a folder as a full path or with `./` at its start, the file of
`--runtime-key` holds no key that can be used, the tools that write are off, or several copies of the program can serve
one client over the transport. A mount at run time lives in one copy of the program only.

| Status | Exit code | What to do |
|---|---|---|
| 400 | 2 | name a folder of layouts with --runtime-source, add --allow-writes with --audit-file, and use the transport stdio; or leave out --allow-runtime-mounts |

## audit-file-missing

**No place for the audit log.** Tools that change something are on, and no audit file was given.

| Status | Exit code | What to do |
|---|---|---|
| 400 | 2 | add --audit-file PATH, or leave out --allow-writes |

## no-transport

**No transport is built in.** The program was built without any Cargo feature that lets a client connect.

| Status | Exit code | What to do |
|---|---|---|
| 500 | 70 | build the program with a transport, such as the Cargo feature `stdio` or `http` |

## connection-failed

**The connection failed.** The first message was an answer or a request that is not MCP, or the
connection broke.

| Status | Exit code | What to do |
|---|---|---|
| 502 | 5 | check that the client speaks MCP 2026-07-28 over this transport |

## server-fault

**The server has a fault.** It stopped while it served a client, because of a mistake in the program.

| Status | Exit code | What to do |
|---|---|---|
| 500 | 70 | start the server again, and report it with the last lines of the log |

## parts-invalid

**The parts of this server do not fit together.** Two tools or features have the same name, or the
name, version, or description of the server is not valid. This is a mistake in the source code.

| Status | Exit code | What to do |
|---|---|---|
| 500 | 70 | correct the source code of the server; `just check` finds this before a release |

## start-failed

**The program could not start.** Logging or the asynchronous runtime could not start.

| Status | Exit code | What to do |
|---|---|---|
| 500 | 70 | try again, and report it if it happens each time |
