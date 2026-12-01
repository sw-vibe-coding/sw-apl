#!/usr/bin/env bash
# Seed one reg-rs transcript test per samples/*.apl. Existing
# tests are skipped; rebase intentionally with scripts/reg.sh rebase.
#
# Every test is created with the normalize filter, so a sample may
# print a value that cannot come back the same -- a clock reading, a
# processor time -- by labeling it (VARIES). See the filter's own
# comments and docs/testing.md. The filter changes nothing in a
# transcript with no such label, so it is on for all of them and one
# less thing to remember when a sample later grows one.
#
# Usage: scripts/reg-seed.sh [pattern]
#        scripts/reg-seed.sh --all      recreate every test
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
export REG_RS_DATA_DIR="$PWD/tests/reg-rs"
mkdir -p "$REG_RS_DATA_DIR"
(cd components/cli && cargo build --release --quiet -p sw-apl)
(cd components/e95 && cargo build --release --quiet -p sw-apl2)
# Samples deliberately left unseeded, and why. Without this the --all
# recreate sweeps them back in, which is how they arrived once before.
#   14-multiline    a comment-only leftover from sw-cor24-apl that
#                   describes )LIST and )RUN, which are not APL\360.
skip_seed="14-multiline"

pattern="${1:-}"
recreate=""
[ "$pattern" = "--all" ] && { recreate="yes"; pattern=""; }
filter="bash scripts/normalize-apl-output.sh"
# A sample names its mode as a workspace does, on its first line: one
# that begins `⍝!MODES (B)` runs in (B) '75, `⍝!MODES (C)` in (C) '80.
# Any other runs in the default, (A) '70. A deck, samples/*.deck, is
# (U) '74's: punched cards, one a line (docs/mode-u.md). One that
# begins `⍝!MODES (E)` is (E) '95's, run by its own binary, sw-apl2.
mode_of() {
    if [[ "$1" == *.deck ]]; then echo " --mode 74"
    elif head -1 "$1" | grep -q '^⍝!MODES (B)$'; then echo " --mode 75"
    elif head -1 "$1" | grep -q '^⍝!MODES (C)$'; then echo " --mode 80"
    elif head -1 "$1" | grep -q '^⍝!MODES (D)$'; then echo " --mode 83"
    elif head -1 "$1" | grep -q '^⍝!MODES (E)$'; then echo "2"
    fi
}
for f in samples/*.apl samples/*.deck; do
    base="$(basename "$f")"; base="${base%.*}"
    [[ " $skip_seed " == *" $base "* ]] && continue
    [ -n "$pattern" ] && [[ "$base" != *"$pattern"* ]] && continue
    name="apl-sample-$base"
    if [ -f "$REG_RS_DATA_DIR/$name.rgt" ]; then
        [ -z "$recreate" ] && { echo "  skip $name"; continue; }
        reg-rs remove -p "$name" >/dev/null
    fi
    echo "  create $name"
    reg-rs create -t "$name" -c "target/release/sw-apl$(mode_of "$f") -f $f" \
        --timeout 60 --desc "Transcript of $f" --preprocess "$filter"
done
reg-rs run -q && echo "ALL PASS" || echo "SOME FAILURES"
