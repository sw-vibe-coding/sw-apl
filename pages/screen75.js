// (B) '75's screen in 3D: the 5100's 16 lines of 64 characters, light
// green on black, drawn into a canvas that model75.js gives the
// model's screen. What is drawn is the session's last 16 lines as the
// 2D screen shows them -- each line of the paper folded at 64, the
// line being typed last -- with the cursor where the typing is.

// The canvas, in the screen's proportions (108 mm by 80 mm), and the
// text's place in it.
export const TEX = { width: 1280, height: 948, cols: 64, rows: 16, left: 56, top: 64, cell: 51 };
const INK = "#cfeccf";
const FONT = '"APL385 Unicode", ui-monospace, monospace';

// What the screen shows: the paper, the line being typed after it,
// and where the cursor is, counted in characters from the start.
export function shown(paper, line) {
  const waiting = line.classList.contains("waiting");
  const typed = waiting ? "" : line.textContent;
  const lead = ["prompt", "before"].reduce((n, id) => n + document.getElementById(id).textContent.length, 0);
  const text = paper.textContent + typed;
  return { text, caret: waiting ? -1 : paper.textContent.length + lead };
}

// Draw `state`, as `shown` gives it, on the 2D context `g`.
export function paint(g, { text, caret }) {
  g.fillStyle = "#050605";
  g.fillRect(0, 0, TEX.width, TEX.height);
  const width = (TEX.width - 2 * TEX.left) / TEX.cols;
  g.font = `${Math.round(width * 1.6)}px ${FONT}`;
  g.textBaseline = "top";
  g.fillStyle = INK;
  g.shadowColor = "rgba(150, 230, 160, .5)";
  g.shadowBlur = 6;
  const rows = folded(text, caret).slice(-TEX.rows);
  rows.forEach(({ chars, cursor }, r) => {
    const y = TEX.top + r * TEX.cell;
    chars.forEach((c, k) => g.fillText(c, TEX.left + k * width, y));
    if (cursor >= 0) g.fillRect(TEX.left + cursor * width, y + TEX.cell * 0.86, width, TEX.cell * 0.08);
  });
  g.shadowBlur = 0;
}

// The text's rows, each line folded at 64 columns, with the cursor's
// column on the row it is on (-1 elsewhere).
function folded(text, caret) {
  const rows = [];
  let n = 0;
  for (const line of text.split("\n")) {
    const chars = [...line];
    for (let k = 0; k === 0 || k < chars.length; k += TEX.cols) {
      const piece = chars.slice(k, k + TEX.cols);
      const at = caret - n - k;
      const last = k + TEX.cols >= chars.length;
      const here = at >= 0 && at <= piece.length && (at < TEX.cols || last);
      rows.push({ chars: piece, cursor: here ? Math.min(at, TEX.cols - 1) : -1 });
    }
    n += chars.length + 1;
  }
  return rows;
}
