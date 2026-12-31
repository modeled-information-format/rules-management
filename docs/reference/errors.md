# Errors

When a command cannot run, it prints one problem to standard error, in the form of RFC 9457: text on a terminal, else JSON. The field `type`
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
- **Cause:** The user's file has `layers`. This version cannot read them, and does not leave them out in silence.
- **Fix:** Remove `layers` until a version can read them.

## layer-name-invalid

- **Status:** 400. **Exit code:** 4.
- **Cause:** An organization layer is named `user` or `project`.
- **Fix:** Choose another name.

## rules-refused

- **Status:** 422. **Exit code:** 4.
- **Cause:** A document or the project file has a fault. The field `faults` lists each one.
- **Fix:** Correct the files, then run `rules-management check`.

## git-failed

- **Status:** 500. **Exit code:** 5.
- **Cause:** Trunk reading is on, and `git` is not installed or reports an error.
- **Fix:** Correct what Git reports, or use `--no-git-trunk`.

## ontology-unusable

- **Status:** 500. **Exit code:** 70.
- **Cause:** The ontology in the program cannot be used. This is a bug.
- **Fix:** Report it.
