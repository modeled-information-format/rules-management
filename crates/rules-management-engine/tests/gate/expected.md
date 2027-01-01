# Rules for this project

Set: 3 rules, 1 preference, 1 undecided. Part 1 of 1.

## Rules (binding)

### Names from the register

- When writing a fixture, the assistant shall use names from the public register. `data.no-real-names`, project

  An invented example.

### No force-push

- The assistant shall not force-push. `git.no-force-push`, example-org, locked

  An invented example.

### Tests with the fix

- When fixing a defect, the assistant shall add a test in the same commit. `tests.write-first`, project

  An invented example.

## Preferences (not binding)

### Short sentences

- When writing prose, the assistant shall keep each sentence under 25 words. `writing.short-sentences`, user

  An invented example.

## Undecided

- `rust.no-unwrap` is left out: the project has no risk tier. `.config/rules-management/config.toml` can set it.

## Notes

- A waiver of example-org lifts its lock on `data.no-real-names` for this project. Reason: The fixtures quote a public register. Owner: Data lead. Last day: 2027-03-31.
- The entry `git.no-force-push` of user is not used. example-org locked the rule.
- The project excludes `git.no-force-push`. example-org locked it, so the exclusion has no effect.
