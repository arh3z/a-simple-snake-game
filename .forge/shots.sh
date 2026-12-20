#!/usr/bin/env bash
# Compares the screenshots of a base ref (default FORGE_BASE) with those of the working tree.
# Usage: bash .forge/shots.sh [ref] [--same]
#   --same  exit 1 if any screenshot differs (tasks that must not change the picture)
# Base shots go to shots/base, current ones to shots/new. The base is built in a temporary
# git worktree next to the repository, with FORGE_LOCAL_FILES copied in, and removed afterwards.
# Exit status: 0 done (and identical with --same), 1 differences with --same, 2 error.
set -u
top=$(git rev-parse --show-toplevel) || exit 2
cd "$top" || exit 2
# shellcheck source=/dev/null
source .forge/config.sh || { echo "ERROR: no se puede leer .forge/config.sh"; exit 2; }

ref="$FORGE_BASE"
same=0
for arg in "$@"; do
  case "$arg" in
    --same) same=1 ;;
    *) ref="$arg" ;;
  esac
done

if [ -z "${FORGE_SHOTS_CMD:-}" ]; then
  echo "SIN CAPTURAS: FORGE_SHOTS_CMD está vacío en .forge/config.sh"
  exit 0
fi

mkdir -p .forge/tmp
base="$(dirname "$top")/.$(basename "$top")-forge-base"

# Runs the screenshot command in folder $1, writing into $2 (relative to $1).
# On Linux without a display it uses xvfb-run when available.
# CARGO_TARGET_DIR is unset: a build folder shared by both copies can make the current copy reuse
# the base binary, and every screenshot would wrongly come out identical.
shoot() {
  local dir="$1" out="$2"
  (
    cd "$dir" || exit 2
    unset CARGO_TARGET_DIR
    if [ "$(uname -s)" = "Linux" ] && [ -z "${DISPLAY:-}" ] && command -v xvfb-run >/dev/null; then
      xvfb-run -a -s "-screen 0 1280x1024x24" bash -c "$FORGE_SHOTS_CMD \"\$0\"" "$out"
    else
      bash -c "$FORGE_SHOTS_CMD \"\$0\"" "$out"
    fi
  )
}

cleanup() {
  git worktree remove --force "$base" >/dev/null 2>&1
  git worktree prune >/dev/null 2>&1
}

cleanup
if [ -e "$base" ]; then
  echo "ERROR: $base existe y no es una copia de git. Bórrala a mano y repite."
  exit 2
fi
if ! git worktree add --detach "$base" "$ref" >/dev/null 2>&1; then
  echo "ERROR: no se puede crear la copia de '$ref'."
  exit 2
fi
for f in "${FORGE_LOCAL_FILES[@]}"; do
  if [ -e "$top/$f" ]; then
    mkdir -p "$base/$(dirname "$f")"
    cp -R "$top/$f" "$base/$f"
  fi
done

rm -rf shots/base shots/new
mkdir -p shots
echo "Capturas de $ref..."
if ! shoot "$base" "shots/out" > .forge/tmp/shots-base.log 2>&1; then
  echo "ERROR al generar las capturas de $ref. Detalle en .forge/tmp/shots-base.log:"
  tail -n 20 .forge/tmp/shots-base.log
  cleanup
  exit 2
fi
cp -R "$base/shots/out" shots/base
cleanup

echo "Capturas de la rama actual..."
if ! shoot "$top" "shots/new" > .forge/tmp/shots-new.log 2>&1; then
  echo "ERROR al generar las capturas actuales. Detalle en .forge/tmp/shots-new.log:"
  tail -n 20 .forge/tmp/shots-new.log
  exit 2
fi

hash_of() { sha256sum "$1" | cut -d' ' -f1; }
differ=0
names=$( { ls shots/base; ls shots/new; } 2>/dev/null | sort -u )
for n in $names; do
  if [ ! -e "shots/base/$n" ]; then echo "NUEVA     $n"; differ=1
  elif [ ! -e "shots/new/$n" ]; then echo "FALTA     $n"; differ=1
  elif [ "$(hash_of "shots/base/$n")" = "$(hash_of "shots/new/$n")" ]; then echo "IGUAL     $n"
  else echo "DISTINTA  $n"; differ=1
  fi
done

if [ "$same" -eq 1 ] && [ "$differ" -eq 1 ]; then
  echo "Las capturas no coinciden con $ref y la tarea pide que sean iguales."
  exit 1
fi
exit 0
