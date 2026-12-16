// (B) '75's screen in 3D: the 5100's 16 lines of 64 characters, light
// green on black, as screentext.js draws a text screen, in a canvas
// that model75.js gives the model's screen.

// At the version this module was fetched at, as apl.js fetches.
const at = new URL(import.meta.url).search;
const text = await import(`./screentext.js${at}`);

// The canvas, in the screen's proportions (108 mm by 80 mm), and the
// text's place in it.
export const TEX = { width: 1280, height: 948, cols: 64, rows: 16, left: 56, top: 64, cell: 51 };

export const shown = text.shown;

export const paint = text.painter(TEX, {
  ink: "#cfeccf",
  glow: "rgba(150, 230, 160, .5)",
  back: "#050605",
  font: '"APL385 Unicode", ui-monospace, monospace',
  size: 1.6,
});
