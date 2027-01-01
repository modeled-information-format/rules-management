# Contributing

## Set up

There are three levels of checks. Each one is longer than the one before, and runs less often.

| Command | Run it | It holds | It needs |
|---|---|---|---|
| `just check` | Before every commit, and after each batch of fixes | The format, the lints, the tests without the examples in the documentation, and the form of the pages and the scripts | [`rustup`](https://rustup.rs) with stable Rust, [`just`](https://just.systems), `actionlint`, ShellCheck, Node 22 or later, and the internet |
| `just gate` | When a piece of work is complete, and once before a pull request is published | `check`, then coverage of at least 90% of the lines, the minimum Rust version, the licences, the examples in the documentation, the documentation build, and two feature sets: no feature, and all of them | Also Rust 1.95, `cargo-llvm-cov` with the Rust component `llvm-tools`, and `cargo-deny` |
| `just release` | Before a release, and at no other time | `gate`, then every feature alone | Also `openssl` if you have the feature `auth` or `input` |

`just gate` and `just release` print how long each step took. When a step fails, correct the fault, and then run
that step, each step that the correction could change, and the steps that had not run yet. Do not start again
from the top. Only `just release` needs one complete run, on the commit to be released. Run it when you create the pull
request of the release, and put its result in that pull request.

Then turn on the Git hooks, once for each clone:

```bash
just hooks
```

They run `just check` before each commit and each merge. Nothing runs at a push: the CI workflow runs `just gate`.
If you already have a global hooks folder, each hook here runs your global hook of the same name first. A global
hook of another name, such as `pre-push`, no longer runs in this clone.

## Build the documentation site

`just site` builds the site in `site/` from the pages in `docs/`, writes the demonstration from what the command prints,
and checks every internal link. It needs Node 22.12 or later. It fails if the command no longer does what the
demonstration says. A push to `main` deploys the site to [mif-spec.dev/rules-management](https://mif-spec.dev/rules-management/).

## Make a change

1. Branch from `main`. Never commit to `main`.
2. Write the change with its tests and its documentation.
3. Run `just check`. It has to pass.
4. Commit in the [Conventional Commits](https://www.conventionalcommits.org) style, signed.
5. Open a pull request. It is merged with a squash.
