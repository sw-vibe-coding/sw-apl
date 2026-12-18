# Each components/<name>/ is its own cargo workspace. These recipes
# iterate over every workspace; scope to one with `just check cli`.

default:
    @just --list

# List the component workspaces.
components:
    @ls -1 components

check component="":
    #!/usr/bin/env bash
    set -euo pipefail
    for c in $(just _select "{{component}}"); do
        echo "== $c"; (cd "components/$c" && cargo check --workspace --all-targets)
    done

test component="":
    #!/usr/bin/env bash
    set -euo pipefail
    # The page's pure scripts, when node is here (scripts/check-*.mjs).
    if command -v node >/dev/null; then
        for check in lines carriage printer punch video80; do node "scripts/check-$check.mjs"; done
    fi
    for c in $(just _select "{{component}}"); do
        echo "== $c"; (cd "components/$c" && cargo test --workspace)
    done

# The Emacs mode and Org Babel language, with ERT under a batch
# Emacs. Skipped, and says so, where there is no Emacs.
test-emacs: release
    #!/usr/bin/env bash
    set -euo pipefail
    emacs=${EMACS:-}
    [ -n "$emacs" ] || ! command -v emacs >/dev/null 2>&1 || emacs=emacs
    [ -n "$emacs" ] || [ ! -x /Applications/Emacs.app/Contents/MacOS/Emacs ] || emacs=/Applications/Emacs.app/Contents/MacOS/Emacs
    if [ -z "$emacs" ]; then echo "test-emacs: no Emacs; skipped"; exit 0; fi
    "$emacs" --batch -Q -L docs/emacs -l docs/emacs/test/sw-apl-tests.el -f ert-run-tests-batch-and-exit

clippy component="":
    #!/usr/bin/env bash
    set -euo pipefail
    for c in $(just _select "{{component}}"); do
        echo "== $c"; (cd "components/$c" && cargo clippy --workspace --all-targets -- -D warnings)
    done

fmt component="":
    #!/usr/bin/env bash
    set -euo pipefail
    for c in $(just _select "{{component}}"); do
        (cd "components/$c" && cargo fmt --all)
    done

fmt-check component="":
    #!/usr/bin/env bash
    set -euo pipefail
    for c in $(just _select "{{component}}"); do
        (cd "components/$c" && cargo fmt --all -- --check)
    done

# Repo-wide standards gates: run AFTER `just fmt`, since sw-checklist
# measures LOC and function counts on formatted code. README and other
# top-level markdown are ASCII-only; docs/*.md may contain glyphs.
# CLAUDE.md/AGENTS.md carry an agentrail-managed block with em dashes
# (upstream), so they are checked only outside that block by eye.
gates:
    sw-markdown-checker -f README.md
    sw-markdown-checker -f CHANGES.md
    sw-markdown-checker -f "samples/*.md"
    ./scripts/check-provenance.sh
    ./scripts/check-serve-pages.sh
    sw-checklist

# The full pre-commit gate, in order: format, test, lint, standards.
precommit: fmt clippy test test-emacs fmt-check gates check-literate

# Run, tangle and publish the literate documents (docs/literate/*.org):
# record each block's result, write the workspace each tangles to, and
# export each to pages/literate/. Needs Emacs with htmlize. Commit what
# changes; `just check-literate` fails until you do.
literate: release
    ./scripts/literate.sh

# The literate documents agree with their workspaces, their recorded
# results and their pages. Skipped, and says so, without Emacs.
check-literate: release
    ./scripts/check-literate.sh

# Build the release binaries: sw-apl, sw-apl2, sw-apl-server, aplterm.
release:
    cd components/cli && cargo build --release -p sw-apl
    cd components/e95 && cargo build --release -p sw-apl2
    cd components/web && cargo build --release -p sw-apl-server
    cd components/term && cargo build --release -p aplterm

# Static CLI or server for licheerv (Nano) or luckfox (Pico RV1103).
cross board binary="sw-apl":
    #!/usr/bin/env bash
    set -euo pipefail
    case "{{board}}" in
        licheerv) target=riscv64gc-unknown-linux-musl ;;
        luckfox) target=armv7-unknown-linux-musleabihf ;;
        *) echo "Usage: just cross licheerv|luckfox" >&2; exit 2 ;;
    esac
    case "{{binary}}" in
        sw-apl) component=cli ;;
        sw-apl-server) component=web ;;
        *) echo "Binary must be sw-apl or sw-apl-server" >&2; exit 2 ;;
    esac
    cd "components/$component"
    cargo build --locked --release -p "{{binary}}" --target "$target"

# Everything runs on this machine: the interpreter is a process here
# and the page talks to it over the loopback address. Nothing typed
# is sent anywhere. Library 0 is target/demo/work, so a demo session
# saves into scratch rather than into the checkout's work/; ws/ is
# linked through so )LOAD 1 LIFE finds the shipped workspaces.
#
# Start the local service and open the terminal in a browser, in
# mode 70 or 75: `just demo` or `just demo 75`.
demo mode="70": release
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p target/demo/work
    ln -sfn "$PWD/ws" target/demo/ws
    url=http://127.0.0.1:8360/
    ( sleep 1
      if command -v open >/dev/null; then open "$url"
      elif command -v xdg-open >/dev/null; then xdg-open "$url"
      else echo "open $url"; fi ) &
    echo "A 2741 in a terminal instead: target/release/aplterm"
    exec target/release/sw-apl-server --library target/demo --mode {{mode}}

# Build the browser demo into pages/. Needs wasm-pack and the
# wasm32-unknown-unknown target:
#   cargo install wasm-pack
#   rustup target add wasm32-unknown-unknown
#
# Build the WebAssembly session into pages/wasm.
pages:
    cd components/web/crates/apl-wasm && \
      wasm-pack build --release --target web --no-pack \
        --out-dir ../../../../pages/wasm
    # The timeline the site opens on, in its own WebAssembly, from
    # data/timeline.json. wasm-pack writes a .gitignore and type
    # declarations into the out-dir; neither belongs in pages/.
    cd components/timeline/crates/apl-timeline-web && \
      wasm-pack build --release --target web --no-pack \
        --out-dir ../../../../pages/timeline
    rm -f pages/timeline/.gitignore pages/timeline/*.d.ts
    # (U) '74's page, deck.html: the decks, each card's holes and the
    # batch run, in a WebAssembly of their own.
    cd components/u74/crates/apl-u74-web && \
      wasm-pack build --release --target web --no-pack \
        --out-dir ../../../../pages/u74
    rm -f pages/u74/.gitignore pages/u74/*.d.ts
    # (E) '95's page, apl2.html: sw-apl2's session, in its own
    # WebAssembly.
    cd components/e95/crates/apl-e95-web && \
      wasm-pack build --release --target web --no-pack \
        --out-dir ../../../../pages/e95
    rm -f pages/e95/.gitignore pages/e95/*.d.ts
    # The version every file below demo.html is fetched at. It is a
    # digest of what a visitor actually runs, so a rebuild that
    # changed nothing does not invalidate a cache, and one that
    # changed anything invalidates all of it at once. The page asks
    # for this file uncached; it is build output, like pages/wasm.
    # The on-screen board's data: the keymap it draws itself from
    # and what each glyph is called. Both are copies made here, so
    # that neither is copied in the repository.
    ./scripts/gen-board.sh
    ./scripts/stamp-pages.sh
    # The keyboard picture is not ours and is share-alike, so it goes
    # into the bundle with the terms it travels under. A page that
    # shows it is a redistribution like any other.
    mkdir -p pages/redistributed/apl-keyboard
    cp images/redistributed/apl-keyboard/APL-keybd2.svg \
       images/redistributed/apl-keyboard/APL-keybd2-board.svg \
       images/redistributed/apl-keyboard/LICENSE \
       images/redistributed/apl-keyboard/ATTRIBUTION.md \
       pages/redistributed/apl-keyboard/
    # three.js, for (A)'s 3D view, goes in with its terms too.
    mkdir -p pages/redistributed/three
    cp -R images/redistributed/three/. pages/redistributed/three/
    # The font is public domain, but it is still not ours: it goes in
    # with the same two files, so the bundle says whose it is.
    mkdir -p pages/redistributed/apl385-font
    cp images/redistributed/apl385-font/APL385.woff2 \
       images/redistributed/apl385-font/LICENSE \
       images/redistributed/apl385-font/ATTRIBUTION.md \
       pages/redistributed/apl385-font/

# Serve pages/ so the demo can be tried before anything is published.
# This sends the two headers SharedArrayBuffer needs, so the page is
# isolated on the first response and loads once. A published demo has
# a static host that will not send them and falls back to the service
# worker; `just check-pages` serves without them to keep that covered.
#
# Serve the browser demo at http://127.0.0.1:8361/, or on another port:
# `just pages-serve 8362`.
pages-serve port="8361": pages
    ./scripts/serve-pages.py {{port}} pages

# Check the browser demo in a browser: a first visit, a visit
# holding the worker from an older bundle, and a worker that never
# answers. Needs a Chrome and playwright-core:
#
#   npm install playwright-core
#   CHROME_PATH=/path/to/chrome just check-pages   (if not the default)
#
# Not part of `just test`: a checkout without a browser must still be
# able to run the suite.
check-pages: pages
    node scripts/check-pages.mjs

# Build the demo for publishing and record what was built. GitHub
# Pages serves the tracked pages/ folder, so this is the whole of
# deployment: run it, commit pages/, and push.
#
# Pages sends no headers of its own, so the published page gets its
# cross-origin isolation from the service worker and loads twice on
# a first visit. That path is what `just check-pages` covers by
# serving without the headers.
#
# SW_APL_TS is the moment of publishing in milliseconds since the
# epoch (the owner's ep2ms, or perl's clock), or what the caller set.
# The timeline puts it on every picture's address, and the page loads
# its own code with it from build-info.json, so a browser holding an
# older copy of anything under the same name fetches the new one.
publish:
    #!/usr/bin/env bash
    set -euo pipefail
    clock() { ep2ms 2>/dev/null || perl -MTime::HiRes=time -e 'printf "%d", time*1000'; }
    export SW_APL_TS="${SW_APL_TS:-$(clock)}"
    just pages
    ./scripts/publish-pages.sh
    echo "publish: commit pages/ and push to main; the Pages workflow serves it"

# Run the conformance corpus against the release binary.
conformance:
    ./scripts/run-samples.sh

# Re-render the README session recording (needs vhs, ttyd, ffmpeg).
tape: release
    vhs docs/tapes/mvp.tape

# Regenerate docs/glyphs.txt from data/glyphs.toml.
glyphs:
    ./scripts/gen-glyphs.sh

# Regenerate CHANGES.md from git log.
changes:
    ./scripts/gen-changes.sh

_select component:
    #!/usr/bin/env bash
    if [ -n "{{component}}" ]; then echo "{{component}}"; else ls -1 components; fi

# The reg-rs transcripts on Linux, in Docker, without reg-rs: a fresh
# release build of sw-apl and scripts/reg-portable.py. macOS and Linux
# differ where a test leans on the shell -- a shebang's arguments, a
# heredoc -- and this is where that shows. Needs Docker.
reg-linux:
    #!/usr/bin/env bash
    set -euo pipefail
    docker run --rm -v "$PWD":/src:ro rust:1 bash -c '
      set -e
      mkdir /work && cd /src
      tar --exclude=./target --exclude=./node_modules -cf - . | tar -xf - -C /work
      cd /work/components/cli && cargo build --release -q -p sw-apl
      cd /work && python3 scripts/reg-portable.py'
