#!/usr/bin/env bash
# Guard the minimal shared WASI profile proposal.
#
#   - both committed projections must be byte-identical to what the Rust
#     constants render;
#   - the marked regions of the prose must equal the emitted import sets, so
#     the document and the machine-readable description cannot drift apart.
#     Each capability tier states its three import classes in both places.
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

# The owner ratified the witness tier only. The record must name the same import
# set as the profile, so the ratified tier cannot drift silently.
record=$(sed -n 's/^ *(witness-allowed-imports \(.*\)))$/\1/p' "$ROOT/wasi-ratification.lisp" | tr ' ' '\n' | sed '/^$/d' | sort)
current=$(sed -n 's/^(witness-allowed-imports \. (\(.*\)))$/\1/p' "$ROOT/wasi-profile.lisp" | tr ' ' '\n' | sed '/^$/d' | sort)
if [ -z "$record" ] || [ "$record" != "$current" ]; then
  echo "witness imports differ from the ratified record wasi-ratification.lisp;" >&2
  echo "a ratified tier changes only by the owner's decision" >&2
  exit 1
fi

# Names the emitted projection lists for one region, e.g. witness-allowed-imports.
projected() {
  sed -n "s/^($1 \. (\(.*\)))$/\1/p" "$TMP/wasi-profile.lisp" \
    | tr ' ' '\n' | sed '/^$/d' | sort
}

# Names the prose lists inside one marked region.
prose() {
  awk -v start="<!-- wasi-profile:$1 -->" -v stop="<!-- /wasi-profile:$1 -->" '
    $0 == start { inside = 1; next }
    $0 == stop { inside = 0; next }
    inside && NF { print }' "$DOC" | sort
}

grep -Fq "(tiers . (witness collector))" "$ROOT/wasi-profile.lisp" || {
  echo "the profile must carry both capability tiers" >&2
  exit 1
}

grep -Fq "(default-tier . witness)" "$ROOT/wasi-profile.lisp" || {
  echo "the default tier must stay witness" >&2
  exit 1
}

count() {
  projected "$1" | wc -l | tr -d ' '
}

# Every tier states its three import classes twice -- once in the projection,
# once in the prose -- and the two must agree name for name.
for tier in witness collector; do
  for kind in allowed deferred prohibited; do
    region="$tier-$kind-imports"
    if ! diff -u <(projected "$region") <(prose "$region") > "$TMP/drift-$region"; then
      echo "prose drift: docs/wasi-minimal-profile.md ($region) disagrees with the profile" >&2
      cat "$TMP/drift-$region" >&2
      exit 1
    fi
  done
done

echo "WASI-PROFILE-GREEN tiers=witness,collector witness(allowed=$(count witness-allowed-imports) deferred=$(count witness-deferred-imports) prohibited=$(count witness-prohibited-imports)) collector(allowed=$(count collector-allowed-imports) deferred=$(count collector-deferred-imports) prohibited=$(count collector-prohibited-imports)) ratified=false"
