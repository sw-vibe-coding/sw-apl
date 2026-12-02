// (E) '95: IBM APL2, Version 2, on a 3279 (docs/mode-e.md). The
// session is sw-apl2's, compiled to WebAssembly (apl-e95-web); this
// page draws the screen, takes the keys and keeps the lines.

const at = new URL(import.meta.url).search;
const here = (path) => new URL(`${path}${at}`, import.meta.url).href;

const wasm = await import(here("./e95/apl_e95_web.js"));
await wasm.default({ module_or_path: here("./e95/apl_e95_web_bg.wasm") });
const keymap = await fetch(here("./keymap.json")).then((r) => r.json()).catch(() => ({}));

const $ = (id) => document.getElementById(id);
const INDENT = "      ";
const ROWS = 31;
const OFF = "\u0001OFF";
const GLYPHS = "←→+-×÷⌈⌊|*⍟○!?~∧∨⍲⍱<≤=≥>≠⍴⍳,↑↓⌽⊖⍉∊⍷⍋⍒⊥⊤⌹⍎⍕⊂⊃≡¨/\\⌿⍀∘.⎕⍞⍝⋄¯∆⍙";
const TRY = [
  ["A nested vector", "(1 2 3) (4 5) 6 (7 8 9 10)"],
  ["Words into a matrix", "⊃'ONE' 'TWO' 'THREE'"],
  ["Depth", "≡'ONE' 'TWO' (2 2⍴⍳4)"],
  ["Into nested items", "1 (2 4) 3+4 5 6"],
  ["A table of mixed items", "3 3⍴'ONE' 1111 22 'TWO' ¯4 5 'THREE' 7 '?'"],
  ["Vector assignment", "(A B)←10 20 ⋄ B A"],
  ["Each column its own width", "2 2⍴1 100 2.5 3"],
  ["Brackets bind first: 4 5 6[3] is an error", "(4 5 6)[3] ⋄ 4 5 6[3]"],
  ["Life: a glider", "M←6 6↑3 3⍴0 1 0 0 0 1 1 1 1 ⋄ M"],
  ["Life: the next generation (enter it again and again)", "M←(3=S)∨M∧4=S←(1⊖T)+(¯1⊖T)+T←M+(1⌽M)+¯1⌽M ⋄ M"],
];
// The keys a non-letter key's APL character is found under: its
// shifted character, as the APL keyboard pairs them.
const SHIFTED = {
  Digit1: "!", Digit2: "@", Digit3: "#", Digit4: "$", Digit5: "%", Digit6: "^", Digit7: "&",
  Digit8: "*", Digit9: "(", Digit0: ")", Minus: "_", Equal: "+", BracketLeft: "{",
  BracketRight: "}", Semicolon: ":", Quote: "\"", Comma: "<", Period: ">", Slash: "?",
};

const lines = ["CLEAR WS"];
const history = [];
let back = 0;

// The screen: the last rows of the session, the input typed under them.
function draw() {
  const pre = $("lines");
  pre.replaceChildren(...lines.slice(-ROWS).map((text) => {
    const div = document.createElement("div");
    div.textContent = text.kind ? text.text : text;
    if (text.kind) div.className = text.kind;
    return div;
  }));
}

// A line entered: echoed at the indent, and what the session shows.
function enter(typed) {
  const line = typed.startsWith(INDENT) ? typed.slice(INDENT.length) : typed.trimStart();
  lines.push({ kind: "in", text: INDENT + line });
  if (line.trim()) history.push(line);
  back = 0;
  const shown = wasm.respond(line);
  const out = shown === "" ? [] : shown.split("\n");
  out.forEach((text, k) => {
    if (text === OFF) lines.push("CLEAR WS");
    else if (k === 0 && /ERROR$|^SYSTEM LIMIT|^INCORRECT COMMAND$/.test(text)) lines.push({ kind: "err", text });
    else lines.push(text);
  });
  $("input").value = INDENT;
  draw();
}

// Type `text` where the cursor is.
function type(text) {
  const input = $("input");
  const [from, to] = [input.selectionStart ?? input.value.length, input.selectionEnd ?? input.value.length];
  input.setRangeText(text, from, to, "end");
  input.focus();
}

// Enter, the history, and Alt with a key for its APL character.
function keys(e) {
  const input = $("input");
  if (e.key === "Enter") { e.preventDefault(); enter(input.value); return; }
  if (e.key === "ArrowUp" || e.key === "ArrowDown") {
    e.preventDefault();
    back = Math.max(0, Math.min(history.length, back + (e.key === "ArrowUp" ? 1 : -1)));
    input.value = INDENT + (back ? history[history.length - back] : "");
    return;
  }
  if (!e.altKey || e.ctrlKey || e.metaKey) return;
  const key = e.code.startsWith("Key") ? e.code.slice(3) : SHIFTED[e.code];
  const glyph = key && keymap[key];
  if (glyph) { e.preventDefault(); type(glyph); }
}

// The controls: the characters, the examples, the keys.
function controls() {
  for (const g of GLYPHS) {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = g;
    b.addEventListener("click", () => type(g));
    $("glyphs").append(b);
  }
  TRY.forEach(([name, line], i) => $("try").append(new Option(name, String(i))));
  $("try").addEventListener("change", () => {
    const pick = TRY[Number($("try").value)];
    if (pick) { $("input").value = INDENT + pick[1]; $("input").focus(); }
    $("try").value = "";
  });
  $("input").addEventListener("keydown", keys);
  $("screen").addEventListener("click", () => $("input").focus());
}

controls();
draw();
$("input").focus();
