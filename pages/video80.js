// (C) '80's screen printing what the session sends, a line at a time.
//
// The TRS-80 printed fast, but not at once: a reader could catch the
// screen before it scrolled away. APL80's manual says holding the
// space bar freezes printed output; the TRS-80's Shift-@ paused it
// until another key was pressed; and BREAK stopped it. This is all
// three, over a queue of lines each shown after the time it takes.
// Nothing waits on the printing but the keyboard: the page asks
// `idle` before it takes a line, as it does of the 2741.

// The time a line takes: a little for the line, a little more for each
// character in it -- about ten full lines a second, so a screenful
// takes a second and a half.
const LINE_MS = 30;
const CHAR_MS = 1;

export function pace(text) {
  return LINE_MS + CHAR_MS * text.length;
}

// A screen. `show` puts text on it; `wait` is the clock, which a test
// replaces.
export function video({ show, wait = setTimeout }) {
  const queue = [];
  const waiting = [];
  let held = false;
  let paused = false;
  // The wait in progress, if any. Each is a token: one left over from
  // before BREAK finds it is not the current one and does nothing.
  let current = null;
  const settle = () => {
    for (const f of waiting.splice(0)) f();
  };
  // Show the next line and wait its time, unless held or paused.
  const next = () => {
    current = null;
    if (held || paused) return;
    const text = queue.shift();
    if (text === undefined) return settle();
    show(text);
    const token = {};
    current = token;
    wait(() => current === token && next(), pace(text));
  };
  const busy = () => queue.length > 0 || current !== null;
  const go = () => {
    if (!current) next();
  };
  return {
    // Print `text`; `now` when it was typed, and so is shown at once.
    write(text, now = false) {
      if (now) return show(text);
      queue.push(...(text.match(/[^\n]*\n|[^\n]+/g) ?? []));
      go();
    },
    // The prompt is the line being typed; there is nothing to print.
    prompt() {},
    // BREAK: what is still to print is dropped.
    flush() {
      queue.length = 0;
      current = null;
      held = paused = false;
      settle();
    },
    // Run `f` once nothing is left to print.
    idle(f) {
      if (busy()) waiting.push(f);
      else f();
    },
    busy,
    // The space bar, down and up.
    hold(on) {
      held = on;
      if (!on) go();
    },
    // Shift-@, and the key that ends it.
    pause() {
      paused = true;
    },
    resume() {
      paused = false;
      go();
    },
    paused: () => paused,
  };
}
