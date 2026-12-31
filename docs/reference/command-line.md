# Command line

```text
rules-management [OPTIONS] check|show|hook [--format pretty|json]
```

| Command | Prints | `--format` without a value given |
|---|---|---|
| `check` | Every fault of every layer and of the project file, on the trunk and in the working folder | `pretty` on a terminal, else `json` |
| `show` | The rules for the project | `pretty`, always: it is the text for the assistant |
| `show --working` | The same, with the project's files in the working folder | `pretty` |
| `hook` | Where the rules are, for a session start. It reads no file | `pretty` on a terminal, else the JSON that Claude Code reads |

## Options

| Option | Default | Does |
|---|---|---|
| `--project FOLDER` | The nearest folder upward, below the home folder, with a project file or a `.git` | Names the project |
| `--git-trunk`, `--no-git-trunk` | Off | Reads the project's rules from the trunk. Runs `git`, and never fetches |
| `--git-trunk-ref REF` | The branch that `origin/HEAD` names | Names another trunk |
| `--git-trailer`, `--no-git-trailer` | Off | For the later command `record`. No command uses it yet |

The home folder cannot be a project, because its `.config` holds the user's own file.

## Files

| File | Holds |
|---|---|
| `~/.config/rules-management/config.toml` | The user's file |
| `~/.local/share/rules-management/rules/` | The user's rules |
| `.config/rules-management/config.toml` in the project | The project file |
| `.config/rules-management/rules/` in the project | The project's rules |

`XDG_CONFIG_HOME` and `XDG_DATA_HOME` move the first two. Every `.md` file in a rules folder, and in the folders in it, has to be a valid
document. Other files are ignored.

The user's file. The command line wins over it, and a project file cannot set these keys:

```toml
[git]
trunk = true
trailer = false
trunk_ref = "origin/develop"
```

The project file is described in the [design](../specs/rules-management/design.md#the-project-file).

## Exit codes

| Code | Means |
|---|---|
| 0 | Done |
| 1 | `check` found a fault |
| 2 | The command line is wrong |
| 4 | A file or folder is missing or not valid. See [errors](errors.md) |
| 5 | Git failed |
| 70 | A bug |
