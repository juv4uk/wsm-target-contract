#!/usr/bin/env bash
# Guard the minimal shared WASI profile proposal.
#
#   - both committed projections must be byte-identical to what the Rust
#     constants render;
#   - the marked regions of the prose must equal the emitted import sets, so
#     the document and the machine-readable description cannot drift apart.
#
# The profile is a proposal awaiting owner ratification; this script asserts
# that it still says so.
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
DOC="$ROOT/docs/wasi-minimal-profile.md"
cd "$ROOT"

[ -f "$DOC" ] || { echo "wasi profile proposal missing: docs/wasi-minimal-profile.md" >&2; exit 1; }

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

cargo run -q -p wsm-os-target --example emit_wasi_profile > "$TMP/wasi-profile.lisp"
cargo run -q -p wsm-os-target --example emit_wasi_profile -- --json > "$TMP/wasi-profile.json"

cmp -s "$TMP/wasi-profile.lisp" "$ROOT/wasi-profile.lisp" || {
  echo "wasi-profile.lisp is stale; regenerate it:" >&2
  echo "  cargo run -p wsm-os-target --example emit_wasi_profile > wasi-profile.lisp" >&2
  exit 1
}

cmp -s "$TMP/wasi-profile.json" "$ROOT/wasi-profile.json" || {
  echo "wasi-profile.json is stale; regenerate it:" >&2
  echo "  cargo run -p wsm-os-target --example emit_wasi_profile -- --json > wasi-profile.json" >&2
  exit 1
}

grep -Fq "(ratified . false)" "$ROOT/wasi-profile.lisp" || {
  echo "the profile must not claim ratification" >&2
  exit 1
}

grep -Fq "(status . proposal-awaiting-owner-ratification)" "$ROOT/wasi-profile.lisp" || {
  echo "the profile lost its unratified status marker" >&2
  exit 1
}

# Names the emitted projection lists for one import class.
projected() {
  sed -n "s/^($1-imports \. (\(.*\)))$/\1/p" "$TMP/wasi-profile.lisp" \
    | tr ' ' '\n' | sed '/^$/d' | sort
}

# Names the prose lists inside one marked region.
prose() {
  awk -v start="<!-- wasi-profile:$1-imports -->" -v stop="<!-- /wasi-profile:$1-imports -->" '
    $0 == start { inside = 1; next }
    $0 == stop { inside = 0; next }
    inside && NF { print }' "$DOC" | sort
}

for kind in allowed deferred prohibited; do
  if ! diff -u <(projected "$kind") <(prose "$kind") > "$TMP/drift-$kind"; then
    echo "prose drift: docs/wasi-minimal-profile.md ($kind-imports) disagrees with the profile" >&2
    cat "$TMP/drift-$kind" >&2
    exit 1
  fi
done

echo "WASI-PROFILE-GREEN allowed=$(projected allowed | wc -l) deferred=$(projected deferred | wc -l) prohibited=$(projected prohibited | wc -l) ratified=false"
