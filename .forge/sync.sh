#!/usr/bin/env bash
# Brings the base branch up to date and removes local forge branches whose pull request is merged.
# Usage: bash .forge/sync.sh
# Prints one line per forge branch (phase-*, review-*, plan):
#   MERGED <branch>        merged on GitHub; the local branch has been deleted
#   OPEN   <branch> <url>  pull request still open: Rares has to merge it first
#   CLOSED <branch> <url>  closed without merging
#   NOPR   <branch>        no pull request yet: unfinished work to resume
# Exit status: 0 ready (on the base branch, up to date), 3 an open pull request,
# 4 a branch without pull request, 2 error.
set -u
top=$(git rev-parse --show-toplevel) || exit 2
cd "$top" || exit 2
# shellcheck source=/dev/null
source .forge/config.sh || { echo "ERROR: no se puede leer .forge/config.sh"; exit 2; }

if [ -n "$(git status --porcelain)" ]; then
  echo "ERROR: hay cambios sin commit:"
  git status --short
  exit 2
fi
if ! git fetch --prune origin >/dev/null 2>&1; then
  echo "ERROR: git fetch ha fallado (¿red o credenciales?)"
  exit 2
fi

status=0
for b in $(git for-each-ref --format='%(refname:short)' refs/heads/ | grep -E '^(phase-|review-|plan$)'); do
  st=$(gh pr view "$b" --repo "$FORGE_REPO" --json state,url -q '.state + " " + .url' 2>/dev/null) || st="NONE"
  case "$st" in
    MERGED*)
      [ "$(git branch --show-current)" = "$b" ] && git switch -q "$FORGE_BASE"
      git branch -D "$b" >/dev/null && echo "MERGED $b"
      ;;
    OPEN*)   echo "OPEN   $b ${st#OPEN }"; status=3 ;;
    CLOSED*) echo "CLOSED $b ${st#CLOSED }" ;;
    *)       echo "NOPR   $b"; [ "$status" -eq 0 ] && status=4 ;;
  esac
done

if [ "$status" -eq 0 ]; then
  git switch -q "$FORGE_BASE" || exit 2
  git pull -q --ff-only origin "$FORGE_BASE" || { echo "ERROR: no se puede actualizar $FORGE_BASE"; exit 2; }
  echo "BASE   $FORGE_BASE $(git rev-parse --short HEAD)"
fi
exit "$status"
