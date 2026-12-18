// The page: a keyboard, a channel, a worker, a paper to print on,
// and somewhere to keep what )SAVE writes.
//
// The keyboard is the 2741's, and it is the same keyboard aplterm
// has: apl-keyboard compiled to WebAssembly, holding the keymap, the
// overstrike table and the cells a line is made of. The page sends it
// keystrokes and draws what it hands back, and never learns what an
// overstrike is.
// The version this page was fetched at, passed on to everything it
// fetches. demo.html reads it from version.txt, which the build
// writes and the page asks for uncached, so the page, the worker and
// the WebAssembly are always one build and never three.
//
// `ts` is the moment the page loaded, passed on the same way. It makes
// every address this visit fetches one no cache has seen, so a browser
// holding an older copy of anything cannot be handed it again.
const VERSION = new URL(import.meta.url).searchParams.get("v") ?? "";
const LOADED = new URL(import.meta.url).searchParams.get("ts") ?? "";
const query = (pairs) => {
  const kept = pairs.filter(([, value]) => value);
  return kept.length ? "?" + new URLSearchParams(kept).toString() : "";
};
const stamped = (path) => `${path}${query([["v", VERSION], ["ts", LOADED]])}`;

const { default: init, Board, Trs80 } = await import(stamped("./wasm/apl_wasm.js"));
const { build, striking, trs80 } = await import(stamped("./board.js"));
const { pasteLines } = await import(stamped("./lines.js"));
const { crt, room } = await import(stamped("./crt.js"));
const { desk } = await import(stamped("./desk.js"));
const { selectric } = await import(stamped("./selectric.js"));
const { greenbar } = await import(stamped("./greenbar.js"));
const { views } = await import(stamped("./views2741.js"));
const { video } = await import(stamped("./video80.js"));

// Must agree with channel.rs, which is where these are documented.
const SIZE = 64 * 1024;
const BODY = 12;
const STATE = 0;
const LENGTH = 1;
const ATTN = 2;
const WAITING = 0;
const READY = 1;
const CLOSED = 2;

const paper = document.getElementById("paper");
const boardEl = document.getElementById("board");
const prompt = document.getElementById("prompt");
const line = document.getElementById("line");
const before = document.getElementById("before");
const after = document.getElementById("after");

// Lines entered, and where the reader is looking in them.
//
// The CLI has this through rustyline and the page had nothing, which
// was the one thing the terminal could do that the page could not.
// It lives here rather than in the keyboard crate because recall is
// a property of this terminal, not of the 2741 map: `ArrowUp` and
// `ArrowDown` reach `Act::Ignore` in `act`, so the page may claim
// them without touching anything below it.
const history = [];

// Where in `history` the reader is. At `history.length` they are on
// the line they are typing, which is held in `draft` so that walking
// down past the end gives it back -- a reader half way through a line
// who looked at history has not abandoned it.
let at = 0;
let draft = "";

// The keyboard, and whether it is our turn to type.
let board = null;
let typing = false;

// The channel, once run() has made it. The board taps through the
// same send() the physical keyboard does, so there is one path from
// a finished line to the session and not two.
let wire = null;

// What the carriage puts on the page, appended as it comes, so that a
// line the terminal has not finished is carried on.
//
// A Private Use Area character is drawn as a dim dot, its code point
// on hover. (B)'s atomic vector holds U+E000 plus its index where the
// 5110 had a character sw-apl cannot hold as one -- a control code, a
// reserved position -- and no font draws those. Only the drawing
// changes: the characters themselves are what the session holds.
const PUA = /[\uE000-\uF8FF]/;
// In (C) a shifted letter is held as its lower-case code and drawn as
// the TRS-80 drew it: the capital, with a dot at its left.
const dotted = (el, text) => {
  if (MODE !== "C") return void el.append(text);
  for (const piece of text.split(/([a-z])/)) {
    if (!piece) continue;
    if (!/^[a-z]$/.test(piece)) {
      el.append(piece);
      continue;
    }
    const dot = document.createElement("span");
    dot.className = "dot";
    dot.textContent = piece;
    el.append(dot);
  }
};
// (C)'s screen, the TRS-80's 64 by 16, once the bundle is running.
// Everything printed goes to it, obeying the terminal codes (C) sends
// for the TRS-80's own (home, clear, PRINT @), and the paper draws its
// 16 lines with the line being typed at its cursor, as on the TRS-80.
let screen = null;
const render = () => {
  const { rows, row, col } = JSON.parse(screen.shown());
  const typed = [prompt, before, after].reduce((n, el) => n + el.textContent.length, 0);
  paper.replaceChildren();
  dotted(paper, rows.slice(0, row).map((r) => r + "\n").join("") + rows[row].slice(0, col));
  paper.append(line);
  const rest = rows.slice(row + 1).map((r) => "\n" + r).join("");
  dotted(paper, rows[row].slice(col + typed) + rest);
};
// What is printed, on the paper as it is: (C)'s screen, or the paper
// itself. (A) reaches this through its printer, a character at a time.
const ink = (text) => {
  if (screen) {
    screen.print(text);
    return render();
  }
  for (const piece of text.split(/([\uE000-\uF8FF])/)) {
    if (!piece) continue;
    if (!PUA.test(piece)) {
      dotted(paper, piece);
      continue;
    }
    const dot = document.createElement("span");
    dot.className = "pua";
    dot.textContent = "\u00b7";
    dot.title = `U+${piece.codePointAt(0).toString(16).toUpperCase()}`;
    paper.append(dot);
  }
  paper.scrollTop = paper.scrollHeight;
};
// Print `text`: in (A) by the 2741, paced, unless it was `typed` and
// so is on the paper already as the reader typed it.
const put = (text, typed = false) => (printing ? printing.write(text, typed) : ink(text));

const stop = (why) => {
  typing = false;
  line.classList.add("waiting");
  prompt.textContent = "";
  put(why + "\n");
};

// Draw the line being typed, with the carriage where the keyboard
// says it is.
const draw = (state) => {
  before.replaceChildren();
  after.replaceChildren();
  dotted(before, state.before);
  dotted(after, state.text.slice(state.before.length));
  line.classList.toggle("pending", state.pending);
  striking(state.pending ? [...state.before].at(-1) ?? "" : "", state.missed);
  if (state.bell) {
    line.animate([{ opacity: 1 }, { opacity: 0.3 }, { opacity: 1 }], 140);
  }
  if (screen) render();
};

// Cross-origin isolation, without which there is no SharedArrayBuffer
// and so no way for the session's thread to block. The service worker
// adds the headers a static host will not; the page then has to be
// built again under it, because the response that built this one was
// fetched before the worker could touch it.
//
// The count is what stops a reload loop on a browser that will not
// isolate whatever we do, and it is cleared on success so that a
// later visit is not still carrying a refusal from an older build.
const RELOADS = "apl-isolation-reloads";

// Where library 0 lives between visits. A worker cannot reach local
// storage, so the page reads it before the session starts and writes
// it back whenever the session says library 0 has changed.
//
// It is this browser's, on this machine: a workspace saved here is
// not in another browser, not on another machine, and not anywhere
// but the tab it was typed in. Nothing is sent anywhere.
const LIBRARY = "apl-library-0";

// The modes, by the letter the page and the board use and the word the
// session reads. A session is in one mode for as long as it lasts, so
// changing mode is starting another.
const MODES = { A: "70", B: "75", C: "80", D: "83" };

// Which mode this visit is in: the address says, or else the mode the
// last visit was in, or else (B). The address is what the timeline's
// links set, so it works where nothing can be remembered; the memory
// brings a reader back to the mode they left. The page opens in (B),
// the owner's choice; the CLI and the service keep (A) as theirs.
const CHOSEN = "apl-mode";
function chosen() {
  const asked = new URL(location.href).searchParams.get("mode")?.toUpperCase();
  if (asked in MODES) return asked;
  try {
    const kept = localStorage.getItem(CHOSEN);
    if (kept in MODES) return kept;
  } catch { /* private mode: (B) */ }
  return "B";
}
const MODE = chosen();
if (MODE === "C") document.body.classList.add("trs80");
const monitor = MODE === "C" ? room(paper) : null;
// (B) can show its session on the 5100 itself.
const front = MODE === "B" ? crt(paper, line) : null;
// (D) shows its session on the PC's green screen, beside its color one.
const picture = MODE === "D" ? desk(paper, line) : null;
// (A) prints as the 2741 did, a character at a time, overstrikes
// struck as their two parts, on green-bar paper, or in 3D on the
// owner's model of the 2741.
const bar = document.querySelector("nav.bar");
// A button clicked with the mouse does not keep the keyboard: typing
// is the session's, and an Enter typed while the 2741 is still
// printing would otherwise press the button last clicked -- 3D, Close
// -- instead of reaching the line. Tab still reaches them.
document.getElementById("session").addEventListener("mousedown", (e) => {
  if (e.target.closest("nav.bar button, #model button")) e.preventDefault();
});
// (B), (C) and (D) show their machine's screens in a picture of it, or
// the whole machine in 3D.
const MACHINES = {
  B: { model: "model75", screen: "screen75", from: [paper, line], key: "apl-5100-view",
    two: "The 5100's screen, in 2D", three: "The 5100, in 3D" },
  D: { model: "model83", screen: "screen83", from: [paper, line, document.querySelector("#desk canvas.color")],
    key: "apl-pc-view", two: "The desk, in 2D", three: "The PC, in 3D" },
  C: { model: "model80", screen: "screen80", from: [paper], key: "apl-trs80-view",
    two: "The monitor alone", three: "The TRS-80, in 3D" },
};
const pictured = front ?? monitor ?? (picture && document.getElementById("desk"));
if (pictured) (await import(stamped("./switch3d.js"))).views(bar, pictured, MACHINES[MODE]);
// (A) prints by the 2741, a character at a time; (C) by the TRS-80's
// screen, a line at a time, held by the space bar and paused by
// Shift-@ (video80.js).
const printing = MODE === "A"
  ? selectric(bar, ink, await overstrikes(), views(bar, paper, line, greenbar(paper, line)))
  : MODE === "C" ? video({ show: ink }) : null;
// Help says only what this mode has: each part marked with the modes
// it is for is shown in those alone.
for (const part of document.querySelectorAll("#help [data-modes]")) {
  part.hidden = !part.dataset.modes.includes(MODE);
}
try {
  localStorage.setItem(CHOSEN, MODE);
} catch { /* not remembered; the address still carries it */ }

// Whether the reader has already been told there is nowhere to keep
// a workspace, so they are told once and not after every )SAVE.
let warned = false;

const stored = () => {
  try {
    return localStorage.getItem(LIBRARY) || "{}";
  } catch {
    return "{}";
  }
};

const keep = (work) => {
  try {
    localStorage.setItem(LIBRARY, JSON.stringify(work));
  } catch {
    if (warned) return;
    warned = true;
    put(
      "THIS BROWSER WILL NOT KEEP WORKSPACES. )SAVE AND )LOAD WORK\n" +
        "UNTIL THIS TAB IS CLOSED, AND NOT AFTER IT.\n",
    );
  }
};

// Why the page could not be isolated, in a few words for the one
// line the paper shows. Empty until something has gone wrong.
let refused = "";

async function isolate() {
  if (self.crossOriginIsolated) {
    try { sessionStorage.removeItem(RELOADS); } catch { /* private mode */ }
    renew();
    return true;
  }
  if (!("serviceWorker" in navigator)) {
    refused = "no service workers";
    return false;
  }
  const tries = reloads();
  if (tries >= 3) {
    refused = "still not isolated after reloading";
    console.error("sw-apl: still not isolated after", tries, "reloads");
    // Start the count again, so that a reload by hand -- after the
    // reader has changed something -- gets every try again.
    try { sessionStorage.removeItem(RELOADS); } catch { /* private mode */ }
    await diagnose();
    return false;
  }
  // A worker in charge of a page that is still not isolated after a
  // reload of its own is not ours as it should be: an older build's,
  // or one an earlier visit left half installed. Throw it away and
  // install afresh -- once, not on every load.
  if (navigator.serviceWorker.controller && tries === 1) await forget();
  if (!(await install())) {
    await diagnose();
    return false;
  }
  location.reload();
  return false;
}

// A worker in charge from an older build still isolates the page, but
// it keeps the older build's copy for offline use. Register this
// build's in the background: it fills its own copy, takes over, and
// drops the old one. No reload; the next load is served by it.
function renew() {
  const controller = navigator.serviceWorker?.controller;
  if (!VERSION || !controller) return;
  if (new URL(controller.scriptURL).searchParams.get("v") === VERSION) return;
  navigator.serviceWorker.register(`sw.js${query([["v", VERSION]])}`, { updateViaCache: "none" })
    .catch((error) => console.error("sw-apl: could not renew the worker:", error));
}

// Say when the network is off, which is when the kept copy is serving.
function offline() {
  const shown = document.getElementById("offline");
  if (!shown) return;
  const update = () => { shown.hidden = navigator.onLine; };
  addEventListener("online", update);
  addEventListener("offline", update);
  update();
}

// What this browser says about isolation, when it has not given it:
// logged to the console and shown under Help, so a reader can send
// it. Nothing here changes anything.
async function diagnose() {
  const seen = { url: location.href, isolated: self.crossOriginIsolated,
    shared: typeof SharedArrayBuffer, secure: self.isSecureContext,
    controller: navigator.serviceWorker?.controller?.scriptURL ?? null,
    agent: navigator.userAgent };
  try {
    const all = await navigator.serviceWorker.getRegistrations();
    seen.workers = all.map((r) => ({ scope: r.scope,
      active: r.active?.state ?? null, script: r.active?.scriptURL ?? null,
      waiting: Boolean(r.waiting), installing: Boolean(r.installing) }));
    const page = await fetch(location.href, { cache: "no-store" });
    seen.headers = { coop: page.headers.get("cross-origin-opener-policy"),
      coep: page.headers.get("cross-origin-embedder-policy") };
  } catch (error) { seen.error = String(error); }
  const text = JSON.stringify(seen, null, 1);
  console.error("sw-apl: diagnosis", text);
  const shown = document.getElementById("diagnosis");
  if (shown) { shown.textContent = text; shown.hidden = false; }
}

// Count this reload, and say how many came before it in this tab.
// Without session storage there is no counting, so it reloads once
// and lets the load after it decide.
function reloads() {
  try {
    const tries = Number(sessionStorage.getItem(RELOADS) || 0);
    sessionStorage.setItem(RELOADS, String(tries + 1));
    return tries;
  } catch {
    return navigator.serviceWorker.controller ? 3 : 0;
  }
}

// Install the isolation worker and wait until it is running. A
// browser that refuses -- "the operation was aborted" is the usual
// words -- is most often holding a registration an earlier visit or
// build left broken, so every registration this site has is thrown
// away and it is tried again, three times in all.
//
// The worker's address carries the build, and is never taken from
// the HTTP cache, so a new build always installs a new worker rather
// than a copy of the old one a static host said could be kept.
async function install() {
  // The build only, not the moment: a new address for the worker on
  // every visit would install a new worker on every visit.
  const script = `sw.js${query([["v", VERSION]])}`;
  let last = null;
  for (let attempt = 1; attempt <= 3; attempt++) {
    try {
      const registration = await navigator.serviceWorker.register(
        script, { updateViaCache: "none" });
      await running(registration);
      return true;
    } catch (error) {
      last = error;
      console.error(`sw-apl: the isolation worker would not install (try ${attempt}):`, error);
      await forget();
      await new Promise((done) => setTimeout(done, 400 * attempt));
    }
  }
  refused = blocked() ? "this browser is blocking site data for this site"
    : `the isolation worker would not install: ${last?.name ?? "error"}`;
  return false;
}

// Resolve once the registration's worker is active, or fail if it
// is thrown out or does not get there in ten seconds.
function running(registration) {
  return new Promise((resolve, reject) => {
    const check = () => {
      if (registration.active) return resolve();
      const worker = registration.installing || registration.waiting;
      if (!worker) return reject(new Error("no worker"));
      worker.addEventListener("statechange", () => {
        if (worker.state === "redundant") return reject(new Error("redundant"));
        check();
      }, { once: true });
    };
    setTimeout(() => reject(new Error("timed out")), 10000);
    check();
  });
}

// Unregister every service worker this site has, and empty its
// caches. The isolation worker caches nothing, but an older build or
// a half-finished install might have left something behind.
async function forget() {
  try {
    for (const r of await navigator.serviceWorker.getRegistrations()) await r.unregister();
  } catch (error) { console.error("sw-apl: could not unregister:", error); }
  try {
    for (const key of await caches.keys()) await caches.delete(key);
  } catch { /* no caches to clear */ }
}

// True when the browser will not let this site keep anything, which
// stops a service worker as surely as it stops local storage.
function blocked() {
  try {
    localStorage.setItem("apl-probe", "1");
    localStorage.removeItem("apl-probe");
    return false;
  } catch {
    return true;
  }
}

// Libraries beyond 0 and 1, named in libraries.json beside the page:
// each a number, a name, and the URL of an index -- a static site's
// library.json, listing its workspace files and their modes. Every
// file is fetched before the session starts and handed to it, as
// library 1 is baked in; the session then lists and loads them by
// mode, read-only. The owner's workspaces repository is library 2,
// EXTENDED. A library that will not load is said so on the paper, and
// the session starts without it.
const LIBRARY_WAIT = 8000;
async function libraries() {
  let wanted = [];
  try {
    const found = await fetch(stamped("libraries.json"), { cache: "no-store" });
    wanted = found.ok ? await found.json() : [];
  } catch { return []; }
  const got = await Promise.all(wanted.map(library));
  return got.filter(Boolean);
}

// One library: its index, then every file it lists, by key -- the
// file's name less .apl.ws, which says the modes it runs in.
async function library({ number, name, index }) {
  const signal = AbortSignal.timeout(LIBRARY_WAIT);
  const get = async (url, as) => {
    const r = await fetch(url, { signal, cache: "no-cache" });
    if (!r.ok) throw new Error(`${r.status} ${url}`);
    return as === "json" ? r.json() : r.text();
  };
  try {
    const at = new URL(index, location.href);
    // raw.githubusercontent.com advertises a five-minute cache for a
    // branch URL. A library is loaded once per session, so give this
    // session's index and files a fresh URL and never bind a demo to an
    // older branch snapshot held by an intermediary.
    const fresh = String(Date.now());
    at.searchParams.set("_", fresh);
    const list = await get(at, "json");
    const work = {};
    await Promise.all(list.workspaces.map(async ({ file }) => {
      const url = new URL(file, at);
      url.searchParams.set("_", fresh);
      work[file.replace(/\.apl\.ws$/, "")] = await get(url, "text");
    }));
    return { number: String(number), name, place: at.href, work };
  } catch (error) {
    console.error(`sw-apl: library ${number} (${name}) would not load:`, error);
    put(`LIBRARY ${number} (${name}) COULD NOT BE LOADED.\n`);
    return null;
  }
}

// How long to wait for the session's first frame before saying it is
// not coming. Starting it is a worker, a fetch and a WebAssembly
// instantiation, which is slow on a cold cache and not this slow.
const PATIENCE = 10000;

// Keep the session exactly as tall as the viewport really is.
//
// `100dvh` is the viewport with the browser's own UI retracted, which
// is not the same as the viewport there is right now: the URL bar
// slides in and out as a page is scrolled, and pinch-zoom changes it
// again. visualViewport is the one that knows, so the session is
// sized from it and follows it.
//
// Not for an on-screen keyboard, which is the usual reason to reach
// for this: nothing on this page is focusable -- no input, no
// textarea, nothing contenteditable, because keystrokes are read off
// the window -- so a phone cannot raise its keyboard over it. That is
// what the board on the page is for.
function viewport() {
  const seen = window.visualViewport;
  if (!seen) return;
  const fit = () =>
    document.documentElement.style.setProperty("--vh", `${seen.height}px`);
  seen.addEventListener("resize", fit);
  seen.addEventListener("scroll", fit);
  fit();
}

// Start the session and wire the keyboard to it.
async function run() {
  viewport();
  controls();
  offline();
  if (!(await isolate())) {
    // One line. A reader who cannot run it needs to know that and
    // where to look, not an essay on service workers -- the rest is
    // under Help.
    stop(`NO SHARED MEMORY IN THIS BROWSER: ${refused || "not isolated"}. SEE HELP.`);
    return;
  }
  await init();
  const extra = await libraries();
  board = new Board(MODE);
  if (MODE === "C") {
    screen = new Trs80();
    render();
  }
  const channel = new SharedArrayBuffer(SIZE);
  const header = new Int32Array(channel, 0, 3);
  const body = new Uint8Array(channel, BODY);
  const worker = new Worker(stamped("worker.js"), { type: "module" });
  // A worker that dies before it says anything leaves a prompt that
  // ignores typing, and a reader cannot tell that from a slow load
  // and has no reason to suspect their own cache. So say it.
  const watchdog = setTimeout(
    () =>
      stop(
        "THE SESSION DID NOT START. THIS BROWSER MAY BE HOLDING AN\n" +
          "OLDER COPY OF THE PAGE OR OF THE INTERPRETER.\n" +
          "CLEAR SITE DATA FOR THIS SITE AND RELOAD -- a plain reload\n" +
          "will not replace a worker that is already cached.",
      ),
    PATIENCE,
  );
  // A frame is a string; library 0 is an object. That is the whole
  // of the difference, because only one of the two is the protocol.
  worker.onmessage = (event) => {
    clearTimeout(watchdog);
    if (typeof event.data === "string") return show(JSON.parse(event.data));
    return keep(event.data.work);
  };
  worker.onerror = () => {
    clearTimeout(watchdog);
    stop("The session could not be started.");
  };
  worker.postMessage({ channel, stored: stored(), mode: MODES[MODE], libraries: extra });
  wire = { header, body };
  listen(header, body);
  await keyboard();
  await built();
  // A tab that goes away is a terminal that hung up.
  addEventListener("pagehide", () => {
    Atomics.store(header, STATE, CLOSED);
    Atomics.notify(header, STATE);
  });
}

// Whether the board was up last time. A reader who wants it should
// not have to ask on every visit, and one who does not must not be
// nagged.
const SHOWN = "apl-board-shown";

// Draw the board, wire its keys, and hang the two controls off it.
// A tap goes through the same Board the physical keyboard does, so
// an overstrike begun by tapping can be finished by typing.
async function keyboard() {
  const tap = (sends) => {
    // A key ends a Shift-@ pause, as on the TRS-80, and types nothing.
    if (printing?.paused?.()) return printing.resume();
    if (!typing) return;
    const state = JSON.parse(strike(sends));
    if (state.submit) return send(wire.header, wire.body, board.take());
    draw(state);
  };
  // (C) has a board of APL80's characters; the others the 2741's.
  if (MODE === "C") {
    trs80(boardEl, tap, {
      brk: attention,
      hold: (on) => printing.hold(on),
      pause: () => printing.pause(),
    });
  }
  else await build(boardEl, stamped, tap, attention, MODE);

  const button = document.getElementById("show-board");
  const reveal = (show) => {
    boardEl.hidden = !show;
    button.setAttribute("aria-pressed", String(show));
    try {
      localStorage.setItem(SHOWN, show ? "1" : "");
    } catch { /* private mode: it just will not be remembered */ }
  };
  button.addEventListener("click", () => reveal(boardEl.hidden));
  let was = false;
  try {
    was = Boolean(localStorage.getItem(SHOWN));
  } catch { /* as above */ }
  reveal(was);
}

// Help and the mode tabs, which must work before anything else does:
// the page that cannot start a session sends the reader to Help, and
// a tab is a way to try again.
function controls() {
  tabs();
  const help = document.getElementById("help");
  // Always from the top: Help is read from its start, not from
  // wherever a reader last left it.
  document.getElementById("show-help").addEventListener("click", () => {
    help.showModal();
    help.scrollTop = 0;
  });
  // A click on the backdrop lands on the dialog itself, outside its
  // box: that closes it, as the X and Escape do.
  help.addEventListener("click", (event) => {
    const box = help.getBoundingClientRect();
    const inside = event.clientX >= box.left && event.clientX <= box.right
      && event.clientY >= box.top && event.clientY <= box.bottom;
    if (event.target === help && !inside) help.close();
  });
}

// The mode's name, the one mode this page runs: a mode is chosen from
// the timeline. A tap shows what its tooltip says, because a touch
// screen has no hover to show it.
function tabs() {
  const about = document.getElementById("mode-about");
  const here = document.querySelector(`.mode-name [data-mode="${MODE}"]`);
  here.hidden = false;
  about.textContent = here.title;
  here.addEventListener("click", () => void (about.hidden = !about.hidden));
}

// What this page is running, for the colophon. It comes out of
// build-info.json, which `just publish` writes, so there is nowhere
// else for it to be written down and go stale. A page served
// straight out of a checkout has no such file and says so.
async function built() {
  const said = document.getElementById("built");
  try {
    const info = await fetch(stamped("build-info.json"), { cache: "no-store" })
      .then((r) => (r.ok ? r.json() : null));
    if (!info) throw new Error("no build-info.json");
    // build(host sha yyyymmddThhmm), as the X_eTaL pages say it.
    const when = info.built_at.replace(/[-:]/g, "").slice(0, 13);
    said.textContent = `build(${info.host} ${info.commit.split(" ")[0]} ${when})`;
    said.title += `; ${info.commit}, bundle ${info.version}`;
  } catch {
    said.textContent = "build(working tree, not recorded)";
  }
}

// What a tapped key does to the line. The control keys stand for the
// keystrokes they are: the board does not get its own state machine,
// because then the two could disagree about a pending overstrike.
function strike(sends) {
  switch (sends) {
    case "backspace":
      return board.press("Backspace", false, false);
    case "overstrike":
      return board.press("]", true, false);
    case "return":
      return board.press("Enter", false, false);
    default:
      return board.paste(sends);
  }
}

// The two characters each overstrike is struck as, which (A)'s printer
// strikes one over the other; none, if the table cannot be had.
async function overstrikes() {
  try {
    return await fetch(stamped("overstrikes.json")).then((r) => r.json());
  } catch {
    return {};
  }
}

// Print one frame and take the typing it asks for.
function show(frame) {
  for (const text of frame.lines) put(text + "\n");
  // What (D)'s AP205 drew, on the color display.
  if (frame.picture && picture) picture(frame.picture);
  // Printed while a statement runs: it is still running, and the
  // next frame follows.
  if (frame.more) return;
  // The keyboard unlocks once the 2741 has finished printing, the
  // prompt last: the indent spaced over, as the terminal did it.
  if (!printing) return ready(frame);
  if (frame.prompt && !frame.off) printing.prompt(frame.prompt);
  printing.idle(() => ready(frame));
}

// The session waits for a line: prompt, and take the typing.
function ready(frame) {
  if (frame.off || frame.prompt === null) return stop("Session ended.");
  prompt.textContent = frame.prompt;
  if (screen) render();
  typing = true;
  line.classList.remove("waiting");
  // A (B) [n⎕] puts the statement in the line, to be typed over in
  // place as on the 5110; Return enters it as it then stands.
  if (frame.offer) draw(JSON.parse(board.paste(frame.offer)));
  if (pasted) next();
}

// A paste of several lines, the ones not yet run and what stays in the
// line after them; null when there is none.
let pasted = null;

// The next pasted line, typed and entered as if by hand, each once the
// session waits for a line again; when none is left, what stays goes
// into the line, the caret where the paste ended.
function next() {
  const line = pasted.lines.shift();
  board.press("c", true, false);
  if (line !== undefined) {
    board.paste(line);
    return send(wire.header, wire.body, board.take());
  }
  let state = JSON.parse(board.paste(pasted.rest));
  for (let i = pasted.at; i < pasted.rest.length; i++) {
    state = JSON.parse(board.press("ArrowLeft", false, false));
  }
  pasted = null;
  draw(state);
}

// Put a typed line in the channel and wake the session.
function send(header, body, text) {
  // The paper keeps what was typed, as a printing terminal would:
  // the prompt, the line, and the answer under it.
  put(prompt.textContent + text + "\n", true);
  // Remember it, unless it is blank or the line just entered: a
  // history full of one repeated line is not worth walking.
  if (text.trim() && text !== history.at(-1)) history.push(text);
  at = history.length;
  draft = "";
  const bytes = new TextEncoder().encode(text);
  const fits = Math.min(bytes.length, body.length);
  body.set(bytes.subarray(0, fits));
  // An attention raised as the last run was finishing would otherwise
  // sit in its slot and stop this line the instant it started.
  Atomics.store(header, ATTN, 0);
  Atomics.store(header, LENGTH, fits);
  Atomics.store(header, STATE, READY);
  Atomics.notify(header, STATE);
  typing = false;
  line.classList.add("waiting");
  prompt.textContent = "";
  draw(JSON.parse(board.press("Unidentified", false, false)));
}

// ATTN: stop the run in progress.
//
// It is a store into the channel's attention slot and nothing else,
// because nothing else can reach a busy worker: a worker reads its
// messages only when its thread is idle, and a run never is. The
// interpreter polls the slot inside every primitive and between the
// lines of every function, so a loop of lines and one long statement
// both stop. Only while the session is busy -- at the prompt there is
// nothing to stop, and a flag left set would stop the next line.
function attention() {
  // ATTN drops the pasted lines not yet run, and what is still to
  // print is printed at once.
  pasted = null;
  printing?.flush();
  if (typing || !wire) return;
  Atomics.store(wire.header, ATTN, 1);
}

// (C)'s keys while its screen prints, as on the TRS-80: the space bar
// held freezes the printing (APL80's manual), Shift-@ -- the @ key --
// pauses it, and then any other key goes on. Whether the key was one.
function screenKey(event) {
  const alone = ["Shift", "Control", "Alt", "Meta", "CapsLock"].includes(event.key);
  if (event.key === " ") {
    if (!event.repeat) printing.hold(true);
  } else if (event.key === "@") {
    printing.pause();
  } else if (printing.paused() && !alone) {
    printing.resume();
  } else {
    return false;
  }
  event.preventDefault();
  return true;
}

// Walk the history. `step` is -1 for up and 1 for down.
//
// The line being typed is kept the moment the reader steps off it,
// so that coming back down returns it rather than an empty line.
function recall(step) {
  if (!history.length && step < 0) return;
  if (at === history.length && step < 0) draft = board.take();
  const to = Math.min(history.length, Math.max(0, at + step));
  if (to === at) return;
  at = to;
  board.press("c", true, false);
  draw(JSON.parse(board.paste(at === history.length ? draft : history[at])));
}

// Every keystroke goes to the keyboard, and only the ones it claims
// are taken from the browser -- copy still copies, reload still
// reloads.
function listen(header, body) {
  addEventListener("keydown", (event) => {
    // ATTN, before the guard below: that guard ignores keys while the
    // session is busy, and busy is exactly when ATTN is wanted. Escape,
    // and Ctrl-[ which is the same byte. Cmd-[ is left alone: on a Mac
    // it is Back.
    const escape = event.key === "Escape"
      || (event.ctrlKey && !event.metaKey && event.key === "[");
    if (escape && !typing) {
      event.preventDefault();
      return attention();
    }
    if (!typing && printing?.hold && printing.busy() && screenKey(event)) return;
    if (!typing || event.metaKey) return;
    // The arrows the keyboard does not claim are this terminal's.
    if (!event.ctrlKey && !event.altKey
        && (event.key === "ArrowUp" || event.key === "ArrowDown")) {
      event.preventDefault();
      return recall(event.key === "ArrowUp" ? -1 : 1);
    }
    const state = JSON.parse(board.press(event.key, event.ctrlKey, event.altKey));
    if (!state.acted) return;
    event.preventDefault();
    if (state.submit) return send(header, body, board.take());
    draw(state);
  });
  // The space bar let go ends a hold, wherever the printing is.
  addEventListener("keyup", (event) => {
    if (event.key === " ") printing?.hold?.(false);
  });
  addEventListener("paste", (event) => {
    if (!typing) return;
    event.preventDefault();
    // Several lines run one by one, as if typed (lines.js); one stays.
    const text = event.clipboardData.getData("text");
    const split = pasteLines(before.textContent, after.textContent, text);
    if (!split.lines.length) return draw(JSON.parse(board.paste(text)));
    pasted = split;
    next();
  });
}

run();
