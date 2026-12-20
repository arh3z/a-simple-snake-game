#!/usr/bin/env bash
# Runs every command in FORGE_CHECKS and prints one verdict line per command.
# Usage: bash .forge/check.sh
# Exit status: 0 if all pass, 1 if any fails, 2 on a setup error.
# Full output goes to .forge/tmp/check.log; the tail of each failing command is printed.
set -u
top=$(git rev-parse --show-toplevel) || exit 2
cd "$top" || exit 2
# shellcheck source=/dev/null
source .forge/config.sh || { echo "ERROR: no se puede leer .forge/config.sh"; exit 2; }

mkdir -p .forge/tmp
log=.forge/tmp/check.log
: > "$log"
fail=0

for cmd in "${FORGE_CHECKS[@]}"; do
  out=.forge/tmp/check-last.log
  if bash -c "$cmd" > "$out" 2>&1; then
    echo "OK     $cmd"
  else
    echo "FALLA  $cmd"
    echo "------ últimas líneas ------"
    tail -n 40 "$out"
    echo "----------------------------"
    fail=1
  fi
  { echo "### $cmd"; cat "$out"; echo; } >> "$log"
done

rm -f .forge/tmp/check-last.log
if [ "$fail" -eq 0 ]; then echo "TODO OK"; else echo "HAY FALLOS (detalle en $log)"; fi
exit "$fail"
