// (C) '80's screen in 3D: the TRS-80's 64 characters by 16 lines,
// green on black, drawn into a canvas that model80.js lays on the
// monitor's glass. What is drawn is what the page's screen shows: the
// paper's 16 lines, the line being typed among them at its cursor. A
// shifted letter, held as its lower-case code, is the capital with a
// dot at its left, as on the page and as the TRS-80 drew it.

// The canvas, in the glass's proportions (250 mm by 178 mm in the
// model), and the text's place in it: the TRS-80 left a black border
// round its 64 by 16.
export const TEX = { width: 1280, height: 911, cols: 64, rows: 16, left: 64, top: 104, cell: 44 };
const INK = "#4dff7a";
const FONT = 'JuliaMono, "APL385 Unicode", ui-monospace, monospace';

// What the page's screen shows: its lines, and where the cursor is,
// counted in characters from the start of the paper.
export function shown(paper) {
  const caret = paper.querySelector("#caret");
  let at = -1;
  if (caret && paper.contains(caret)) {
    const range = document.createRange();
    range.selectNodeContents(paper);
    range.setEndBefore(caret);
    at = range.toString().length;
  }
  return { text: paper.textContent, caret: at };
}

// Draw `state`, as `shown` gives it, on the 2D context `g`.
export function paint(g, { text, caret }) {
  g.fillStyle = "#020302";
  g.fillRect(0, 0, TEX.width, TEX.height);
  const width = (TEX.width - 2 * TEX.left) / TEX.cols;
  g.font = `700 ${Math.round(width * 1.55)}px ${FONT}`;
  g.textBaseline = "top";
  g.fillStyle = INK;
  g.shadowColor = "rgba(77, 255, 122, .6)";
  g.shadowBlur = 8;
  let n = 0;
  text.split("\n").slice(0, TEX.rows).forEach((row, r) => {
    [...row].slice(0, TEX.cols).forEach((c, k) => glyph(g, c, cellAt(r, k, width)));
    if (caret >= n && caret <= n + row.length) cursor(g, cellAt(r, Math.min(caret - n, TEX.cols - 1), width));
    n += row.length + 1;
  });
  g.shadowBlur = 0;
}

// The top left of row `r`, column `k`, and the cell's size.
function cellAt(r, k, width) {
  return { x: TEX.left + k * width, y: TEX.top + r * TEX.cell, w: width, h: TEX.cell };
}

// One character, a shifted letter as its capital with the dot.
function glyph(g, c, { x, y, w, h }) {
  g.fillText(c.toUpperCase(), x, y);
  if (!/[a-z]/.test(c)) return;
  const d = w * 0.2;
  g.fillRect(x - d * 0.9, y + h * 0.42 - d / 2, d, d);
}

// The cursor, a bar under the character it is at.
function cursor(g, { x, y, w, h }) {
  g.fillRect(x, y + h * 0.86, w, h * 0.1);
}
