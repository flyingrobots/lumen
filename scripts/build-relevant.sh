#!/usr/bin/env bash
# Says whether a change can affect what CI builds and tests.
#
# Input: the changed paths, one per line, on standard input (the output of
# `git diff --no-renames --name-only`; without `--no-renames` a file renamed to a `.gitignore`
# path would be listed by its new name only, and its old path would be missed).
# Output: one line on standard output, in the form GitHub Actions reads from $GITHUB_OUTPUT:
# `build=false` when there is at least one path and every path is a `.gitignore` file (at the
# root or at any depth), otherwise `build=true`. No input prints `build=true`.
#
# Why `.gitignore` alone: git consults it only for untracked files, and CI checks out tracked
# files only, so the build and the tests cannot differ. Anything else builds; a path git
# quotes (a control character, a quote, a backslash) does not match and builds as well.
#
# Used by the `changes` jobs of .github/workflows/ci.yml and gates.yml, which skip their build
# and test steps only on `build=false`.
#
# Needs Bash 3.2 or later. Takes no arguments, reads no environment, changes nothing.
# Exit status: 0 when the line was printed, 2 when given an argument.

is_gitignore() {
  case $1 in
    .gitignore | */.gitignore) return 0 ;;
    *) return 1 ;;
  esac
}

main() {
  set -euo pipefail
  if (($# != 0)); then
    printf 'usage: build-relevant.sh < changed-paths\n' >&2 || :
    return 2
  fi

  local path
  local seen=false
  local build=false
  while IFS= read -r path || [[ -n $path ]]; do
    seen=true
    if ! is_gitignore "$path"; then
      build=true
    fi
  done
  if [[ $seen == false ]]; then
    build=true
  fi
  printf 'build=%s\n' "$build"
}

if [[ ${BASH_SOURCE[0]} == "$0" ]]; then
  main "$@"
fi
