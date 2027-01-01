# rules-management

Keeps rules and preferences for AI assistants, each one statement in one [MIF](https://mif-spec.dev) document. It picks those that fit a
project, combines them from layers, and gives one text.

It serves that text to AI assistants over the Model Context Protocol (MCP).

**State:** the server and the commands work. Organization layers cannot be read yet, and nothing is published.

| Command | Does |
|---|---|
| `rules-management check` | Checks your rules and the project's, and prints every fault |
| `rules-management show` | Prints the rules for the project |
| `rules-management hook` | Prints the text for a session start |
| `rules-management record` | Adds a digest of the rules to a commit message, and logs which rules are behind it. Off by default |
| `rules-management stdio` | Serves the rules and three tools to an assistant |

Start with [your first rule](docs/tutorials/first-rule.md), then [connect Claude Code](docs/how-to/connect-claude-code.md). All pages are in the
[documentation](docs/README.md). [CONTRIBUTING.md](CONTRIBUTING.md) has the checks.
