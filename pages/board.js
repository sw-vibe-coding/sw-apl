// The board a reader taps: the IBM 2741's own keyboard.
//
// The board is the redistributed 2741 picture with a layer of hit
// regions laid over it -- the modern image map. The picture is CC
// BY-SA and is referenced exactly as redistributed, never edited: it
// goes in as an SVG <image>, and everything interactive is drawn over
// it in the same coordinate system, so the keys and their hit regions
// scale together at any size. Where each key is comes from
// board-keys.json, measured out of the picture at build time; what
// each key sends comes from keymap.json, the same file apl-keyboard
// compiles in, so a key sends here what it sends at a terminal.
//
// Four modes, and a fifth in (B). APL and ABC are the two faces every
// 2741 key carries -- the picture shows both on each key -- so they
// are the two shift states of one picture, not two layouts. Under the
// picture in APL mode is a row of the glyphs a 2741 typed by
// overstriking, one tap each, each showing the two it is struck from
// -- the board's Backspace still strikes any pair. Commands
// and Idioms were never on a 2741; they are the board's own, from
// board.json, where a test runs every entry, in each language mode
// only what that mode has.
//
// The IBM 5100 family's keyboard puts every APL symbol on the key a
// 2741 does (5110 APL Reference Manual, Figure 3), so (B) shares this
// board. What the 5110 adds is a CMD key, which with a letter key types
// what is engraved on its front -- a system name, or a character the
// 2741 overstruck -- and CMD is (B)'s fifth mode: those legends.

const NS = "http://www.w3.org/2000/svg";

// The adaptation of the 2741 picture: the original, with a class on
// every glyph saying which face of its key it is on. Drawn inline, not
// as an <image>, so that the page can emphasize one face and dim the
// other. CC BY-SA, like the original; see its ATTRIBUTION.md.
const PICTURE = "redistributed/apl-keyboard/APL-keybd2-board.svg";

// Room to the left of the picture for ATTN, which is wider than the
// key it replaces so its label reads at a normal size.
const PAD = 30;

// What holding shift makes of a US key. keymap.json is keyed by what
// the keyboard sends, so a key's shifted face is the map's entry for
// its shifted character.
const SHIFTED = {
  1: "!", 2: "@", 3: "#", 4: "$", 5: "%", 6: "^", 7: "&", 8: "*",
  9: "(", 0: ")", "-": "_", "=": "+", "[": "{", "]": "}",
  ";": ":", "'": '"', ",": "<", ".": ">", "/": "?",
};

const MODES = [
  ["apl", "APL", "the glyph each key carries"],
  ["abc", "ABC", "the letter or digit each key carries"],
  ["commands", "Commands", "system commands"],
  ["idioms", "Idioms", "short APL expressions"],
  ["cmd", "CMD", "what the 5110's CMD key types with a letter key"],
];

// What sw-apl calls a glyph, for a screen reader and for a hover.
let named = {};

export const name = (glyph) => named[glyph] ?? glyph;

// Both faces of a key. A 2741's unshifted letters are capitals and its
// shifted ones are glyphs; every other key has a glyph or a character
// on each face, and the map says which.
function faces(cap, map) {
  if (/^[A-Z]$/.test(cap)) return { normal: cap, shifted: map[cap] ?? cap };
  const up = SHIFTED[cap] ?? cap;
  return { normal: map[cap] ?? cap, shifted: map[up] ?? up };
}

// Remembered across visits, and never fatal when storage is refused.
const remembered = (key, fallback) => {
  try {
    return localStorage.getItem(key) ?? fallback;
  } catch {
    return fallback;
  }
};
const remember = (key, value) => {
  try {
    localStorage.setItem(key, value);
  } catch { /* private mode: it just will not be remembered */ }
};

const SIZE = "apl-board-size";
const EDGE = "apl-board-edge";
const MODE = "apl-board-mode";
const KEYS = { min: 1.5, max: 3.4, step: 0.35, default: 2.4 };

// Build the board once, for the language mode `letter`, A or B. `tap`
// is given the text a key sends, or one of the words a control key
// stands for; `attn` stops a run, and is apart from `tap` because a
// tap is ignored while the session is busy and busy is exactly when
// ATTN is wanted.
export async function build(root, stamped, tap, attn, letter = "A") {
  const load = (file) => fetch(stamped(file)).then((r) => r.json());
  const [map, layout, lists, drawing] = await Promise.all([
    load("keymap.json"), load("board-keys.json"), load("board.json"),
    fetch(stamped(PICTURE)).then((r) => r.text()),
  ]);
  named = await load("glyph-names.json").catch(() => ({}));
  const parts = await load("overstrikes.json").catch(() => ({}));

  const here = (entry) => !entry.modes || entry.modes.includes(letter);
  const kinds = MODES.filter(([id]) => id !== "cmd" || letter === "B");
  root.append(modes(root, kinds));
  root.append(picture(layout, map, drawing, tap, attn));
  root.append(strikes(lists.overstrikes.filter(here), parts, tap));
  for (const kind of ["commands", "idioms", "cmd"]) {
    if (kinds.some(([id]) => id === kind)) root.append(list(kind, lists[kind].filter(here), tap));
  }
  root.append(controls(tap));
  root.querySelector(".controls").prepend(underKey(root));
  underscore(root, "off");
  root.append(placing(root));
  root.append(credit());
  size(root, Number(remembered(SIZE, KEYS.default)));
  place(root, remembered(EDGE, "bottom"));
  mode(root, remembered(MODE, "apl"));
  return root;
}

// The mode switch: one segment per mode, the current one marked, so a
// reader can see where they are going rather than cycle to find out.
function modes(root, kinds) {
  const bar = document.createElement("div");
  bar.className = "modes";
  bar.setAttribute("role", "tablist");
  bar.setAttribute("aria-label", "keyboard mode");
  for (const [id, label, about] of kinds) {
    const tab = document.createElement("button");
    tab.type = "button";
    tab.dataset.mode = id;
    tab.textContent = label;
    tab.title = about;
    tab.setAttribute("role", "tab");
    tab.addEventListener("click", () => mode(root, id));
    bar.append(tab);
  }
  return bar;
}

// Switch mode: which panel shows, which tab is marked, and what each
// key says it sends.
function mode(root, id) {
  const known = root.querySelector(`.modes [data-mode="${id}"]`) ? id : "apl";
  root.dataset.mode = known;
  const keyboard = known === "apl" || known === "abc";
  root.querySelector(".picture").hidden = !keyboard;
  root.querySelector(".strikes").hidden = known !== "apl";
  root.querySelector(".controls .under").hidden = known !== "abc";
  if (known !== "abc") underscore(root, "off");
  for (const panel of root.querySelectorAll(".list")) {
    panel.hidden = panel.dataset.kind !== known;
  }
  for (const tab of root.querySelectorAll(".modes [role=tab]")) {
    tab.setAttribute("aria-selected", String(tab.dataset.mode === known));
  }
  const face = known === "abc" ? "normal" : "shifted";
  for (const hit of root.querySelectorAll(".hit:not(.wide)")) {
    if (hit.dataset[face] !== "backspace") label(hit, name(hit.dataset[face]));
  }
  remember(MODE, known);
}

// The 2741 itself: the picture, untouched, and a hit region over each
// key in the picture's own units.
function picture(layout, map, drawing, tap, attn) {
  const [w, h] = layout.size;
  const holder = document.createElement("div");
  holder.className = "picture";
  const svg = document.createElementNS(NS, "svg");
  svg.setAttribute("viewBox", `${-PAD} 0 ${w + PAD} ${h}`);
  svg.setAttribute("role", "group");
  svg.setAttribute("aria-label", "IBM 2741 APL keyboard");

  // A plate under the picture: its keys are drawn dark on nothing, and
  // would vanish on a dark page without one.
  svg.append(shape("rect", { class: "plate", x: -PAD, y: 0, width: w + PAD, height: h, rx: 4 }));
  svg.append(inline(drawing, w, h));

  const root = () => holder.closest(".board");
  // The wide keys first, so that where Return's box overlaps the key
  // beside it the ordinary key, drawn after, wins the tap.
  for (const { cap, box } of layout.wide) {
    const hit = wideKey(cap, box, root, tap);
    if (hit) svg.append(hit);
  }
  for (const { cap, box } of layout.keys) {
    if (cap === "ATTN") {
      svg.append(attention(box, attn));
      continue;
    }
    const [x, y, kw, kh] = box;
    const hit = shape("rect", { class: "key hit", x, y, width: kw, height: kh, rx: 2 });
    hit.setAttribute("role", "button");
    if (cap === "BACKSPACE") {
      // On a 2741 backspace moved the carriage back so the next key
      // struck over the last glyph: it was the overstrike key. On the
      // board it is again. Erasing is the Erase key below.
      hit.dataset.plain = "BACKSPACE";
      hit.dataset.normal = hit.dataset.shifted = "backspace";
      label(hit, "backspace: the next glyph strikes over the last; again to cancel");
      hit.addEventListener("click", () => press(hit, () => tap("overstrike")));
    } else {
      const { normal, shifted } = faces(cap, map);
      Object.assign(hit.dataset, { plain: cap, normal, shifted });
      hit.addEventListener("click", () => {
        const board = root();
        const face = board.dataset.mode === "abc" ? normal : shifted;
        press(hit, () => typeKey(board, face, tap));
      });
    }
    svg.append(hit);
  }
  holder.append(svg);
  return holder;
}

// The picture, drawn inline in its own coordinates.
function inline(drawing, w, h) {
  const doc = new DOMParser().parseFromString(drawing, "image/svg+xml");
  const art = document.importNode(doc.documentElement, true);
  for (const [k, v] of Object.entries({ x: 0, y: 0, width: w, height: h, viewBox: `0 0 ${w} ${h}` })) {
    art.setAttribute(k, v);
  }
  art.setAttribute("aria-hidden", "true");
  return art;
}

// A key the picture draws as an outline rather than a rectangle.
//
// Caps Lock is the mode key: a 2741 with shift locked types the glyphs,
// so Caps Lock down is APL and up is ABC, and it is lit to say which.
// Return sends the line, as the button below does. Tab and Shift have
// no meaning at an APL prompt that the modes do not already give, and
// are left inert rather than given an invented one.
function wideKey(cap, box, root, tap) {
  const [x, y, kw, kh] = box;
  const hit = shape("rect", { class: `key hit wide ${cap.toLowerCase()}`, x, y, width: kw, height: kh, rx: 2 });
  hit.setAttribute("role", "button");
  hit.dataset.plain = cap;
  if (cap === "CAPS") {
    label(hit, "Caps Lock: switch between APL glyphs and letters");
    hit.addEventListener("click", () =>
      press(hit, () => mode(root(), root().dataset.mode === "abc" ? "apl" : "abc")));
    return hit;
  }
  if (cap === "RETURN") {
    label(hit, "return, send the line");
    hit.addEventListener("click", () => press(hit, () => tap("return")));
    return hit;
  }
  return null;
}

// ATTN: the key the picture leaves blank at the top left, made wider
// -- outdented into the space left of the row -- so the label reads
// at a normal size. It is where a reader's eye goes for an escape.
function attention(box, attn) {
  const [x, y, kw, kh] = box;
  const left = -PAD + 3;
  const g = shape("g", { class: "key attn" });
  g.setAttribute("role", "button");
  label(g, "ATTN, stop what is running");
  g.append(shape("rect", { x: left, y, width: x + kw - left, height: kh, rx: 3 }));
  const word = shape("text", { x: (left + x + kw) / 2, y: y + kh / 2 });
  word.textContent = "ATTN";
  g.append(word);
  g.addEventListener("click", () => press(g, attn));
  return g;
}

// A key's face, and, while the underscore key is on and the face is a
// letter, the underbar struck over it -- through the board's own
// overstrike, so the line gets the one glyph a 2741 made and Erase
// takes it whole. A letter spends a single tap; it does not spend a
// lock, and nothing but a letter spends either.
function typeKey(board, face, tap) {
  tap(face);
  if (board.dataset.under === "off" || !/^[A-Z]$/.test(face)) return;
  tap("overstrike");
  tap("_");
  if (board.dataset.under === "once") underscore(board, "off");
}

// The underscore key, on the ABC tab, works as a phone's Shift: one
// tap strikes the next letter, a second within QUICK ms locks it for
// every letter, and a tap while it is on lets go.
const QUICK = 450;
const UNDER = {
  off: "underscore the next letter",
  once: "underscoring the next letter; tap again to lock",
  lock: "underscoring every letter; tap to stop",
};

function underKey(root) {
  const key = document.createElement("button");
  key.type = "button";
  key.className = "key under";
  key.textContent = "A\u0332";
  let last = 0;
  key.addEventListener("click", () => {
    const now = Date.now();
    const at = root.dataset.under;
    const quick = at === "once" && now - last < QUICK;
    underscore(root, quick ? "lock" : at === "off" ? "once" : "off");
    last = now;
  });
  return key;
}

// Set the underscore key's state, and say it.
function underscore(root, state) {
  root.dataset.under = state;
  const key = root.querySelector(".controls .under");
  label(key, UNDER[state]);
  key.setAttribute("aria-pressed", String(state !== "off"));
  said.under = UNDER_NOTE[state];
  tell();
}

// What the board is in the middle of, said in words under the line.
// A tooltip needs a mouse; this is how a phone learns what a special
// key did, by tapping it. Shown only while there is something to say.
const said = { strike: "", under: "" };
const UNDER_NOTE = {
  off: "",
  once: "A\u0332 on: the next letter is underscored. Tap A\u0332 again quickly to lock it.",
  lock: "A\u0332 locked: every letter is underscored. Tap A\u0332 to stop.",
};

function tell() {
  const note = document.getElementById("note");
  if (!note) return;
  const text = [said.strike, said.under].filter(Boolean).join(" ");
  note.textContent = text;
  note.hidden = !text;
}

// A strike is waiting over `base`, or none is ("" ). The page calls
// this whenever it draws the line, whichever keyboard began it, and ←
// on the picture is lit while it waits. `missed` is what the keyboard
// says about a strike that just formed no glyph, until the next key.
export function striking(base, missed = "") {
  said.strike = base
    ? `Striking over ${base}: type the character to strike over it, or press \u2190 (Ctrl-]) again or Erase to cancel.`
    : missed;
  document.querySelector('#board .hit[data-plain="BACKSPACE"]')?.classList.toggle("waiting", Boolean(base));
  tell();
}

// A key's name for a screen reader, and its tooltip for a mouse: a
// title attribute on a button, a <title> child in the picture.
function label(el, text) {
  el.setAttribute("aria-label", text);
  if (el.namespaceURI !== NS) {
    el.title = text;
    return;
  }
  const title = el.querySelector("title") ?? el.appendChild(shape("title", {}));
  title.textContent = text;
}

// Show that a key went down, then do what it does.
function press(el, action) {
  el.classList.add("down");
  setTimeout(() => el.classList.remove("down"), 130);
  action();
}

function shape(tag, attrs) {
  const el = document.createElementNS(NS, tag);
  for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, v);
  return el;
}

// The overstrikes: the glyph, and under it the two characters it is
// struck from, so a tap also shows how it is typed with Backspace.
// Only those the language mode has, most used first, as board.json
// lists them.
function strikes(entries, parts, tap) {
  const row = document.createElement("div");
  row.className = "strikes";
  row.setAttribute("aria-label", "overstruck glyphs");
  for (const { insert: glyph } of entries) {
    const [base, over] = parts[glyph] ?? ["", ""];
    const button = document.createElement("button");
    button.type = "button";
    button.className = "strike";
    button.innerHTML = `<span class="glyph"></span><span class="parts"></span>`;
    button.querySelector(".glyph").textContent = glyph;
    button.querySelector(".parts").textContent = `${base}${over}`;
    const how = base ? `: ${name(base)}, backspace, ${name(over)}` : "";
    button.title = `${name(glyph)}${how}`;
    button.setAttribute("aria-label", `${name(glyph)}${how}`);
    button.addEventListener("click", () => tap(glyph));
    row.append(button);
  }
  return row;
}

// Commands or Idioms: one tap each. A command that takes an argument
// is inserted with a space after it and the carriage left there; none
// is ever sent on its own, so a reader always presses Return.
function list(kind, entries, tap) {
  const panel = document.createElement("div");
  panel.className = "list";
  panel.dataset.kind = kind;
  for (const entry of entries) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "entry";
    const said = entry.label ?? entry.insert.trim();
    // A command that takes an argument says so, or `)LOAD` and `)LOAD `
    // look like one button twice.
    const shown = entry.insert.endsWith(" ") ? `${entry.insert.trim()} \u2026` : entry.insert;
    button.innerHTML = `<span class="text"></span><span class="label"></span>`;
    button.querySelector(".text").textContent = shown;
    button.querySelector(".label").textContent = entry.label ? said : "";
    button.title = entry.insert.trim();
    button.setAttribute("aria-label", entry.label ? `${said}: ${entry.insert}` : entry.insert);
    button.addEventListener("click", () => tap(entry.insert));
    panel.append(button);
  }
  return panel;
}

// Space, erase and return. Return is the most important key on the
// board and is drawn so.
function controls(tap) {
  const row = document.createElement("div");
  row.className = "row controls";
  const add = (text, aria, sends, cls) => {
    const button = document.createElement("button");
    button.type = "button";
    button.className = `key ${cls}`;
    button.textContent = text;
    label(button, aria);
    button.addEventListener("click", () => tap(sends));
    row.append(button);
  };
  add("Erase", "erase the last glyph, or cancel a waiting overstrike", "backspace", "erase");
  add("space", "space", " ", "space");
  add("Return ⏎", "return, send the line", "return", "return");
  return row;
}

// Put the board where it was left. Inside the session, which owns the
// window; top means just under the header, above whatever the mode
// shows the session in -- the paper, (B)'s 5100, (D)'s desk, (A)'s
// 2741 -- which is why it is not "before the paper": the paper may be
// inside one of those.
export function place(root, edge) {
  const session = document.getElementById("session");
  const before = edge === "top"
    ? session.querySelector("header").nextSibling
    : session.querySelector(".bar");
  session.insertBefore(root, before);
  root.dataset.edge = edge;
  remember(EDGE, edge);
}

// Set the board's size, clamped, and remember it.
function size(root, rem) {
  const at = Math.min(KEYS.max, Math.max(KEYS.min, rem));
  root.style.setProperty("--key", `${at}rem`);
  root.dataset.size = String(at);
  remember(SIZE, String(at));
  return at;
}

// Where the board sits and how big it is.
function placing(root) {
  const row = document.createElement("div");
  row.className = "row placing";
  const add = (text, aria, onclick, cls = "") => {
    const button = document.createElement("button");
    button.type = "button";
    button.className = `key small ${cls}`;
    button.textContent = text;
    label(button, aria);
    button.addEventListener("click", onclick);
    row.append(button);
  };
  add("⬍", "move the keyboard to the other edge", () => {
    place(root, root.dataset.edge === "top" ? "bottom" : "top");
  }, "pin");
  add("−", "smaller keys", () => size(root, Number(root.dataset.size) - KEYS.step));
  add("+", "bigger keys", () => size(root, Number(root.dataset.size) + KEYS.step));
  return row;
}

// Whose keyboard this is a picture of. Shown exactly when the board
// is, beside the thing it is about.
const ATTRIBUTION =
  "https://github.com/sw-vibe-coding/sw-apl/tree/main/images/redistributed/apl-keyboard";

function credit() {
  const row = document.createElement("div");
  row.className = "row credit";
  const link = document.createElement("a");
  link.href = ATTRIBUTION;
  link.target = "_blank";
  link.rel = "noopener";
  link.textContent = "2741 keyboard image — attribution";
  row.append(link);
  return row;
}

// The board in (C) '80: APL80's characters, each key the character to
// type -- a shifted letter drawn dotted, as the TRS-80 drew it -- with
// the symbol it stands for under it. A tap types the character, as the
// TRS-80's own keys do; Enter and the backspace are the page's. BREAK,
// HOLD and Shift-@ are for the screen while it prints: BREAK stops it,
// HOLD freezes it while pressed, as the space bar held did in APL80,
// and Shift-@ pauses it until another key.
const APL80 = [
  ["x", "×"], ["%", "÷"], ["p", "⍴"], ["i", "⍳"], ["r", "⌽"], ["g", "⍉"],
  ["o", "○"], ["j", "|"], ["h", "⌈"], ["l", "⌊"], ["@", "⍟"], ["n", "~"],
  ["&", "∧"], ["v", "∨"], ["a", "⍲"], ["y", "⍱"], ["$", "≠"], ["k", "≤"],
  ["z", "≥"], ["e", "∊"], ['"', "∘"], ["b", "⊥"], ["t", "⊤"], ["w", "\\"],
  ["q", "⎕"], ["m", "⍞"], ["f", "format"], ["s", "status"], ["d", "axis"],
  ["c", "note"], ["#", "code"], ["u", "peek"], ["_", "minus"], ["-", "negative"],
  ["←", "←"], ["→", "→"], ["↑", "↑"], ["↓", "↓"],
];

export function trs80(root, tap, screen = {}) {
  root.classList.add("trs80-board");
  const keys = document.createElement("div");
  keys.className = "apl80-keys";
  for (const [typed, means] of APL80) {
    const key = document.createElement("button");
    key.type = "button";
    const face = document.createElement("span");
    face.className = /^[a-z]$/.test(typed) ? "face dot" : "face";
    face.textContent = typed;
    const under = document.createElement("small");
    under.textContent = means;
    if ([...means].length > 1) under.className = "word";
    key.append(face, under);
    key.setAttribute("aria-label", `${typed}, ${means}`);
    key.addEventListener("click", () => tap(typed));
    keys.append(key);
  }
  for (const [label, sends] of [["⌫", "backspace"], ["ENTER", "return"]]) {
    const key = document.createElement("button");
    key.type = "button";
    key.className = "wide";
    key.textContent = label;
    key.addEventListener("click", () => tap(sends));
    keys.append(key);
  }
  keys.append(...printKeys(screen));
  root.append(keys);
  return root;
}

// BREAK, HOLD and Shift-@: `screen` has what each does.
function printKeys({ brk, hold, pause }) {
  const made = [];
  const key = (label, name) => {
    const k = document.createElement("button");
    k.type = "button";
    k.className = "wide";
    k.textContent = label;
    k.setAttribute("aria-label", name);
    made.push(k);
    return k;
  };
  if (brk) key("BREAK", "BREAK: stop").addEventListener("click", brk);
  if (pause) key("\u21e7@", "Shift-@: pause until another key").addEventListener("click", pause);
  if (hold) {
    const k = key("HOLD", "Hold: freeze the printing while pressed");
    k.addEventListener("pointerdown", () => hold(true));
    for (const up of ["pointerup", "pointerleave", "pointercancel"]) {
      k.addEventListener(up, () => hold(false));
    }
  }
  return made;
}
