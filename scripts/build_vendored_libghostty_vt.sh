#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
VENDORED_DIR=${VENDORED_GHOSTTY_DIR:-"$ROOT_DIR/vendor/libghostty-vt"}
OPTIMIZE=${LIBGHOSTTY_VT_OPTIMIZE:-ReleaseFast}

if [[ ! -f "$VENDORED_DIR/build.zig" ]]; then
  echo "error: vendored libghostty-vt source not found at $VENDORED_DIR" >&2
  exit 1
fi

cd "$VENDORED_DIR"
# As in build.rs, keep Herdr's release tags out of Ghostty's app version.
"${ZIG:-zig}" build -Demit-lib-vt -Doptimize="$OPTIMIZE" -Dversion-string="$(<LIB_VERSION)" "$@"

echo
printf 'built libghostty-vt in %s/zig-out\n' "$VENDORED_DIR"
