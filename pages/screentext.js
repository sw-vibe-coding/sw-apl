// A text screen in 3D, for the machines whose session scrolls up a
// screen of fixed size -- (B)'s 5100, 64 by 16, and (D)'s PC, 80 by
// 25: the session's last lines, each folded at the screen's width, the
// line being typed last, with the cursor where the typing is, drawn
// into the canvas that the model's screen shows.

// What the screen shows: the paper, the line being typed after it,
// and where the cursor is, counted in characters from the start.
export function shown(paper, line) {
  const waiting = line.classList.contains("waiting");
  const typed = waiting ? "" : line.textContent;
  const lead = ["prompt", "before"].reduce((n, id) => n + document.getElementById(id).textContent.length, 0);
  const text = paper.textContent + typed;
  return { text, caret: waiting ? -1 : paper.textContent.length + lead };
}

// A painter for a screen `tex` -- its canvas's width and height, its
// columns and rows, the text's left and top and a row's height, in the
// canvas's pixels -- in `look`: its ink, glow, background and font.
export function painter(tex, look) {
  return (g, { text, caret }) => {
    g.fillStyle = look.back;
    g.fillRect(0, 0, tex.width, tex.height);
    const width = (tex.width - 2 * tex.left) / tex.cols;
    g.font = `${Math.round(width * look.size)}px ${look.font}`;
    g.textBaseline = "top";
    g.fillStyle = look.ink;
    g.shadowColor = look.glow;
    g.shadowBlur = 6;
    folded(text, caret, tex.cols).slice(-tex.rows).forEach(({ chars, cursor }, r) => {
      const y = tex.top + r * tex.cell;
      chars.forEach((c, k) => g.fillText(c, tex.left + k * width, y));
      if (cursor >= 0) g.fillRect(tex.left + cursor * width, y + tex.cell * 0.86, width, tex.cell * 0.08);
    });
    g.shadowBlur = 0;
  };
}

// The text's rows, each line folded at `cols` columns, with the
// cursor's column on the row it is on (-1 elsewhere).
function folded(text, caret, cols) {
  const rows = [];
  let n = 0;
  for (const line of text.split("\n")) {
    const chars = [...line];
    for (let k = 0; k === 0 || k < chars.length; k += cols) {
      const piece = chars.slice(k, k + cols);
      const at = caret - n - k;
      const last = k + cols >= chars.length;
      const here = at >= 0 && at <= piece.length && (at < cols || last);
      rows.push({ chars: piece, cursor: here ? Math.min(at, cols - 1) : -1 });
    }
    n += chars.length + 1;
  }
  return rows;
}
