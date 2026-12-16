// (E) '95: IBM APL2, Version 2, on a 3279 (docs/mode-e.md). The
// session is sw-apl2's, compiled to WebAssembly (apl-e95-web); this
// page draws the screen, takes the keys and keeps the lines.

const at = new URL(import.meta.url).search;
const here = (path) => new URL(`${path}${at}`, import.meta.url).href;

const wasm = await import(here("./e95/apl_e95_web.js"));
await wasm.default({ module_or_path: here("./e95/apl_e95_web_bg.wasm") });

const $ = (id) => document.getElementById(id);
const VIEW = "e95-view";
const store = {
  get: (k) => { try { return localStorage.getItem(k); } catch { return null; } },
  set: (k, v) => { try { localStorage.setItem(k, v); } catch { /* private mode */ } },
};
const ROWS = 31;
const OFF = "\u0001OFF";
const PICTURE = "\u0001PICTURE ";
// GDDM's colors on the 3279: 0 the default (ours: green), 1 blue,
// 2 red, 3 pink, 4 green, 5 turquoise, 6 yellow, 7 neutral, 8 the
// background; and its line styles as dashes (ours, in pixels).
const COLORS = ["#3fdc5a", "#5b7cff", "#ff5050", "#ff7ad9", "#3fdc5a", "#46e8e0", "#ffe14a", "#f0f0f0", "#000"];
const DASHES = [[], [2, 4], [6, 4], [10, 4, 2, 4], [2, 3, 2, 6], [14, 6], [10, 3, 2, 3, 2, 3], [], null];
const GLYPHS = "←→+-×÷⌈⌊|*⍟○!?~∧∨⍲⍱<≤=≥>≠⍴⍳,↑↓⌽⊖⍉∊⍷⍋⍒⊥⊤⌹⍎⍕⊂⊃≡⌷¨/\\⌿⍀∘.∇⎕⍞⍝⋄¯∆⍙";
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
  ["Graphics through AP 126: a sine wave", "126 ⎕SVO 2 6⍴'CTL126DAT126' ⋄ X←⍳100 ⋄ DAT126←'A SINE WAVE' ⋄ CTL126←514 6,502 5 92 11,514 4,509 0 50,510 100,X,(50+40×1○X÷8),101 ⋄ CTL126"],
  ["Life: the next generation (enter it again and again)", "M←(3=S)∨M∧4=S←(1⊖T)+(¯1⊖T)+T←M+(1⌽M)+¯1⌽M ⋄ M"],
  ["A defined function, fixed from its lines", "⎕FX 'Z←Y ROUND X' '→(0≠⎕NC ''Y'')/RN' 'Y←2' 'RN:Z←(10*-Y)×⌊0.5+X×10*Y' ⋄ ROUND ○1 ⋄ 4 ROUND ○1"],
  ["Load GRAPHS, the plotting workspace, from library 2", ")LOAD 2 GRAPHS"],
  ["GRAPHS: plot sine and cosine (after loading GRAPHS)", "PLOT (1○X) AND (2○X) VS X←(⍳63)÷10"],
  ["GRAPHS: a pie chart with percentages", "'FP' PIECHART 3 1 2 4"],
  ["Define a function with the del (then type its lines)", "∇Z←MEAN X"],
];
// The US keyboard's keys, by the code the browser names each with,
// and the characters each makes, alone and with Shift. Alt's character
// is found by these, not by what the key types with Alt, which on a
// Mac is Option's own character.
const KEYS = [
  ["Backquote", "`~"], ["Digit1", "1!"], ["Digit2", "2@"], ["Digit3", "3#"], ["Digit4", "4$"],
  ["Digit5", "5%"], ["Digit6", "6^"], ["Digit7", "7&"], ["Digit8", "8*"], ["Digit9", "9("],
  ["Digit0", "0)"], ["Minus", "-_"], ["Equal", "=+"],
  ..."QWERTYUIOP".split("").map((c) => [`Key${c}`, c.toLowerCase() + c]),
  ["BracketLeft", "[{"], ["BracketRight", "]}"], ["Backslash", "\\|"],
  ..."ASDFGHJKL".split("").map((c) => [`Key${c}`, c.toLowerCase() + c]),
  ["Semicolon", ";:"], ["Quote", "'\""],
  ..."ZXCVBNM".split("").map((c) => [`Key${c}`, c.toLowerCase() + c]),
  ["Comma", ",<"], ["Period", ".>"], ["Slash", "/?"],
];
const MAKES = new Map(KEYS);

const lines = ["CLEAR WS"];
const history = [];
let back = 0;
// The 3279 in 3D (model3279.js), once it is chosen.
let model = null;

// The screen: the last rows of the session, the input typed under them.
function draw() {
  const pre = $("lines");
  pre.replaceChildren(...lines.slice(-ROWS).map((text) => {
    const div = document.createElement("div");
    div.textContent = text.kind ? text.text : text;
    if (text.kind) div.className = text.kind;
    return div;
  }));
  mirror();
}

// A line entered: echoed after its prompt -- the indent, or the line
// editor's line number -- and what the session shows.
function enter(typed) {
  const prompt = wasm.prompt();
  const line = typed.startsWith(prompt) ? typed.slice(prompt.length) : typed.trimStart();
  lines.push({ kind: "in", text: prompt + line });
  if (line.trim()) history.push(line);
  back = 0;
  const shown = wasm.respond(line);
  const out = shown === "" ? [] : shown.split("\n");
  out.forEach((text, k) => {
    if (text.startsWith(PICTURE)) show(JSON.parse(text.slice(PICTURE.length)));
    else if (text === OFF) lines.push("CLEAR WS");
    else if (k === 0 && /ERROR$|^SYSTEM LIMIT|^INCORRECT COMMAND$/.test(text)) lines.push({ kind: "err", text });
    else lines.push(text);
  });
  $("input").value = wasm.prompt();
  draw();
}

// The graphics field over the screen, as GDDM's ASREAD shows it: the
// picture's marks in the field's rows and columns of the 32 by 80.
function show(picture) {
  const canvas = $("graphics");
  canvas.hidden = false;
  $("hint").hidden = false;
  canvas.focus();
  $("screen").classList.add("graphics");
  const ratio = devicePixelRatio || 1;
  canvas.width = canvas.clientWidth * ratio;
  canvas.height = canvas.clientHeight * ratio;
  const g = canvas.getContext("2d");
  const [cw, ch] = [canvas.width / 80, canvas.height / 32];
  const [row, col, depth, width] = picture.field;
  const [fx, fy, fw, fh] = [(col - 1) * cw, (row - 1) * ch, width * cw, depth * ch];
  // The field in the 3279 Model 3's own proportions, whatever this
  // page's box is: its 32 rows by 80 are 71.2 by 100 in GRAPHPAK's
  // units, so a character cell is 1.78 times as high as it is wide.
  // A circle drawn on it stays a circle.
  const shape = width / (depth * 1.78);
  const [w1, h1] = fw / fh > shape ? [fh * shape, fh] : [fw, fw / shape];
  const [x0, y0] = [fx + (fw - w1) / 2, fy + (fh - h1) / 2];
  const at = ([x, y]) => [x0 + x * w1, y0 + (1 - y) * h1];
  g.save();
  g.beginPath();
  g.rect(fx, fy, fw, fh);
  g.clip();
  for (const m of picture.marks) mark(g, m, at, h1 / depth, ratio);
  g.restore();
  mirror();
}

// One mark: a line in its color, style and width, an area filled, or
// characters with their lower left at the point.
function mark(g, m, at, ch, ratio) {
  const color = COLORS[m.color] ?? (m.color === -2 ? "#fff" : "#000");
  g.strokeStyle = g.fillStyle = color;
  if (m.text !== undefined) {
    g.font = `${ch}px "APL385 Unicode", monospace`;
    g.fillText(m.text, ...at(m.at));
    return;
  }
  const points = (m.line ?? m.area).map(at);
  g.beginPath();
  points.forEach(([x, y], k) => (k ? g.lineTo(x, y) : g.moveTo(x, y)));
  if (m.area) { g.closePath(); g.fill(); return; }
  const dash = DASHES[m.style];
  if (!dash) return;
  g.setLineDash(dash.map((d) => d * ratio));
  g.lineWidth = (m.width === 2 ? 3 : 1.5) * ratio;
  g.stroke();
}

// A key or a click on the graphics brings the session's screen back.
function resume() {
  $("graphics").hidden = true;
  $("hint").hidden = true;
  $("screen").classList.remove("graphics");
  $("input").focus();
  mirror();
}

// Type `text` where the cursor is, back on the session's screen.
function type(text) {
  if (!$("graphics").hidden) resume();
  const input = $("input");
  const [from, to] = [input.selectionStart ?? input.value.length, input.selectionEnd ?? input.value.length];
  input.setRangeText(text, from, to, "end");
  input.focus();
  mirror();
}

// Enter, the history, and Alt with a key for its APL character.
function keys(e) {
  const input = $("input");
  if (!$("graphics").hidden) { e.preventDefault(); resume(); return; }
  if (e.key === "Enter") { e.preventDefault(); enter(input.value); return; }
  if (e.key === "ArrowUp" || e.key === "ArrowDown") {
    e.preventDefault();
    back = Math.max(0, Math.min(history.length, back + (e.key === "ArrowUp" ? 1 : -1)));
    input.value = wasm.prompt() + (back ? history[history.length - back] : "");
    return;
  }
  if (!e.altKey || e.ctrlKey || e.metaKey) return;
  const makes = MAKES.get(e.code);
  const glyph = makes && wasm.alt(makes[e.shiftKey ? 1 : 0]);
  if (glyph) { e.preventDefault(); type(glyph); }
}

// The table of every key: what Alt types with it, alone and with
// Shift, from the layout the interpreter has.
function keyTable() {
  const cell = (text) => Object.assign(document.createElement("td"), { textContent: text });
  for (const [, makes] of KEYS) {
    const [plain, shifted] = [...makes];
    const [alone, withShift] = [wasm.alt(plain), wasm.alt(shifted)];
    if (!alone && !withShift) continue;
    const row = document.createElement("tr");
    row.append(cell(plain.toUpperCase()), cell(alone), cell(withShift === alone ? "" : withShift));
    $("keyrows").append(row);
  }
}

// The controls: the characters, the examples, the keys.
function controls() {
  keyTable();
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
    if (pick && !$("graphics").hidden) resume();
    if (pick) { $("input").value = wasm.prompt() + pick[1]; $("input").focus(); }
    $("try").value = "";
  });
  $("input").addEventListener("keydown", keys);
  for (const e of ["input", "keyup", "click"]) $("input").addEventListener(e, mirror);
  $("model").addEventListener("click", () => $($("graphics").hidden ? "input" : "graphics").focus());
  $("screen").addEventListener("click", () => ($("graphics").hidden ? $("input").focus() : resume()));
  $("graphics").addEventListener("keydown", (e) => { e.preventDefault(); resume(); });
}

// The 3D view's screen, when it is shown: the page's screen as it
// stands, the graphics field over the rows when a picture is up.
function mirror() {
  if (!model || $("model").hidden) return;
  const input = $("input");
  model.show({
    rows: lines.slice(-ROWS).map((text) => (text.kind ? text : { text })),
    input: input.value,
    caret: input.selectionStart ?? input.value.length,
    graphics: $("graphics").hidden ? null : $("graphics"),
  });
}

// The screen on the page or in the 3279 in 3D, remembered.
function views() {
  const button = $("view");
  let loading = null;
  const set = async (three) => {
    document.body.classList.toggle("model3d", three);
    $("model").hidden = !three;
    button.textContent = three ? "2D" : "3D";
    button.title = three ? "The screen alone" : "The screen in the 3279, in 3D";
    store.set(VIEW, three ? "3d" : "2d");
    $($("graphics").hidden ? "input" : "graphics").focus();
    if (!three) return;
    loading ??= import(here("./model3279.js")).then((m) => m.model3279($("model")));
    model = await loading;
    // The glass's texture, for scripts/check-pages.mjs to read.
    $("model").screen = model.canvas;
    model.resize();
    mirror();
  };
  button.addEventListener("click", () => set(!document.body.classList.contains("model3d")));
  // 3D unless 2D was chosen last time, as every demo opens.
  set(store.get(VIEW) !== "2d");
}

controls();
draw();
views();
$("input").focus();
