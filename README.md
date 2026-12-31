# rules-management

Keeps rules and preferences for AI assistants, each one statement in one [MIF](https://mif-spec.dev) document. It picks those that fit a
project, combines them from layers, and gives one text.

**State:** the engine and its commands are being built. There is no MCP server yet, and organization layers cannot be read yet.

| Command | Does |
|---|---|
| `rules-management check` | Checks your rules and the project's, and prints every fault |
| `rules-management show` | Prints the rules for the project |
| `rules-management hook` | Prints the text for a session start |

See the [reference](docs/reference/command-line.md) and all [documentation](docs/README.md). `just check` runs the checks, and `just gate` adds the speed test.
