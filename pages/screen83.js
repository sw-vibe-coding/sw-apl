// (D) '83's screens in 3D: the monochrome display's 25 lines of 80
// characters, green on black, as screentext.js draws a text screen,
// for the left monitor; and the color display's 320 by 200 frame, the
// 2D desk's own canvas, for the right one.

// At the version this module was fetched at, as apl.js fetches.
const at = new URL(import.meta.url).search;
const text = await import(`./screentext.js${at}`);

// The canvas, in the left glass's proportions (253 mm by 198 mm in the
// model), and the text's place in it.
export const TEX = { width: 1280, height: 1000, cols: 80, rows: 25, left: 48, top: 50, cell: 36 };

// What the screens show: the session's, and the color frame.
export function shown(paper, line, frame) {
  return { ...text.shown(paper, line), frame };
}

export const paint = text.painter(TEX, {
  ink: "#5cff8a",
  glow: "rgba(92, 255, 138, .5)",
  back: "#050a06",
  font: '"APL385 Unicode", ui-monospace, monospace',
  size: 1.6,
});
