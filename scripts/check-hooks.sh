#!/usr/bin/env bash
# Checks that a Git hook of this project keeps a check away from the repository that the hook runs in. Git
# gives a hook variables such as GIT_DIR, and in a linked work tree they name the real repository. A check that
# makes a repository of its own would then commit to the real one. Each hook is tried in a repository that is
# made for this, with a check that does exactly that.
#
# usage: scripts/check-hooks.sh
# exit:  0 ok, 1 a hook let the check write to the repository
set -euo pipefail
cd "$(dirname "$0")/.."

# This script may itself run from a hook.
# shellcheck disable=SC2046 # Each name is an argument of its own.
unset $(git rev-parse --local-env-vars)
# No setting or hook of the person who runs this.
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=check GIT_AUTHOR_EMAIL=check@example.invalid
export GIT_COMMITTER_NAME=check GIT_COMMITTER_EMAIL=check@example.invalid

hooks="$PWD/.githooks"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

fail() {
    echo "check-hooks: $1" >&2
    exit 1
}

git init -q --initial-branch=main "$work/real"
git init -q --bare "$work/remote"
cd "$work/real"
mkdir .githooks
cp "$hooks"/* .githooks/
# The check that the hooks run: it makes a repository of its own, and commits there.
cat >justfile <<'END'
check:
    #!/usr/bin/env bash
    set -euo pipefail
    inner="$(mktemp -d)"
    trap 'rm -rf "$inner"' EXIT
    cd "$inner"
    git init -q
    touch made-by-the-check
    git add -A
    git commit -q -m "a commit of the check" --no-verify
END
git add -A
git commit -q -m first
git config core.hooksPath .githooks
git worktree add -q -b side ../linked
cd ../linked

# The commits of a branch, in the order of the alphabet.
subjects() {
    git log --format=%s "$1" | LC_ALL=C sort | paste -sd, -
}
expect() {
    local got
    got="$(subjects side)"
    [ "$got" = "$1" ] || fail "after $2, the branch holds '$got', and not '$1'"
    [ -z "$(git status --porcelain)" ] || fail "after $2, the work tree has changes: $(git status --porcelain | xargs)"
}

touch one
git add one
git commit -q -m second >"$work/log" 2>&1 || fail "pre-commit stopped the commit: $(cat "$work/log")"
expect first,second pre-commit

git -C ../real commit -q --allow-empty -m third --no-verify
git merge -q --no-ff -m merge main >"$work/log" 2>&1 || fail "pre-merge-commit stopped the merge: $(cat "$work/log")"
expect first,merge,second,third pre-merge-commit

git push -q ../remote side >"$work/log" 2>&1 || fail "pre-push stopped the push: $(cat "$work/log")"
expect first,merge,second,third pre-push
[ "$(git -C ../remote rev-parse side)" = "$(git rev-parse side)" ] || fail "the push did not arrive as it was"
echo "ok: the hooks keep a check away from the repository"
