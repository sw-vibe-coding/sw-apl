#!/usr/bin/env bash
# Write pages/version.txt: the version every file below demo.html is
# fetched at.
#
# The page, the worker and the WebAssembly are one build served as
# three files, and a browser caches them separately. demo.html asks
# for this file uncached and stamps everything it loads with what it
# says, so the three cannot drift apart. See docs/terminal.md.
#
# A digest rather than a timestamp: a rebuild that changed nothing
# leaves the version alone and a visitor's cache stands, and a
# rebuild that changed anything moves it and the whole bundle is
# refetched together.
set -euo pipefail
cd "$(dirname "$0")/.."

digest() {
    if command -v sha256sum >/dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi
}

files=(pages/apl.js pages/board.js pages/carriage.js pages/crt.js pages/desk.js pages/lines.js pages/printer.js pages/video80.js pages/selectric.js pages/sound.js pages/greenbar.js pages/views2741.js pages/model2741.js pages/shade2741.js pages/presets.js pages/switch3d.js pages/stage3d.js pages/model75.js pages/screen75.js pages/screentext.js pages/model83.js pages/screen83.js pages/machines/pcdual.glb pages/machines/5100.glb pages/model80.js pages/screen80.js pages/machines/trs80.glb pages/machines/2741.glb pages/machines/2741-mechanism.json pages/deck.html pages/deck.js pages/apl2.html pages/apl2.js pages/model3279.js pages/machines/3279.glb pages/card029.js pages/model029.js pages/punch029.js pages/keyboard029.js pages/job74.js pages/helpers74.js pages/idioms74.js pages/keys029.json pages/machines/029.glb pages/sounds/key.wav pages/sounds/space.wav pages/sounds/return.wav pages/worker.js pages/sw.js
       pages/keymap.json pages/glyph-names.json pages/manifest.json
       pages/board-keys.json pages/board.json pages/overstrikes.json
       images/redistributed/apl-keyboard/APL-keybd2-board.svg
       pages/wasm/apl_wasm.js pages/wasm/apl_wasm_bg.wasm
       pages/timeline/apl_timeline_web.js pages/timeline/apl_timeline_web_bg.wasm
       pages/u74/apl_u74_web.js pages/u74/apl_u74_web_bg.wasm
       pages/e95/apl_e95_web.js pages/e95/apl_e95_web_bg.wasm
       pages/machines/*.webp)
for file in "${files[@]}"; do
    if [ ! -f "$file" ]; then
        echo "stamp-pages: $file is missing; run just pages" >&2
        exit 1
    fi
done

digest "${files[@]}" | digest | cut -c1-16 > pages/version.txt
echo "stamp-pages: pages/version.txt is $(cat pages/version.txt)"
