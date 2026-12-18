// Check pages/video80.js, (C) '80's paced screen, with node alone and
// a clock of its own: nothing waits. `just test` runs it.
import { video, pace } from "../pages/video80.js";

let failed = 0;
const check = (what, got, want) => {
  const [g, w] = [JSON.stringify(got), JSON.stringify(want)];
  if (g !== w) {
    failed += 1;
    console.error(`FAIL ${what}: ${g}, wanted ${w}`);
  }
};

// A clock that runs only when told: `tick()` runs the next wait.
function clock() {
  const waits = [];
  return {
    wait: (f, ms) => waits.push({ f, ms }),
    tick: () => waits.shift()?.f(),
    pending: () => waits.length,
    last: () => waits.at(-1)?.ms,
  };
}
const make = () => {
  const c = clock();
  const shown = [];
  const v = video({ show: (t) => shown.push(t), wait: c.wait });
  return { c, v, shown };
};

// A line at a time, each after the one before has had its time.
{
  const { c, v, shown } = make();
  v.write("ONE\nTWO\nTHREE\n");
  check("first line at once", shown, ["ONE\n"]);
  check("busy while lines are left", v.busy(), true);
  check("a line takes its pace", c.last(), pace("ONE\n"));
  c.tick();
  check("second line after a wait", shown, ["ONE\n", "TWO\n"]);
  c.tick();
  c.tick();
  check("all shown", shown, ["ONE\n", "TWO\n", "THREE\n"]);
  check("idle once shown", v.busy(), false);
}

// A longer line takes longer; a line without its end is a line too.
{
  check("pace grows with the line", pace("A".repeat(64) + "\n") > pace("A\n"), true);
  const { v, shown } = make();
  v.write("NO END");
  check("text with no newline", shown, ["NO END"]);
}

// Idle runs what waits once the last line is shown, and at once when
// nothing is left.
{
  const { c, v } = make();
  let ran = 0;
  v.idle(() => (ran += 1));
  check("idle at once when nothing is queued", ran, 1);
  v.write("A\nB\n");
  v.idle(() => (ran += 1));
  check("idle waits for the printing", ran, 1);
  c.tick();
  c.tick();
  check("idle runs after the last line", ran, 2);
}

// Held, as by the space bar: nothing more until it is let go.
{
  const { c, v, shown } = make();
  v.write("A\nB\nC\n");
  v.hold(true);
  c.tick();
  check("held: nothing more", shown, ["A\n"]);
  check("held: still busy", v.busy(), true);
  check("held: no wait pending", c.pending(), 0);
  v.hold(false);
  check("let go: the next at once", shown, ["A\n", "B\n"]);
  c.tick();
  c.tick();
  check("let go: the rest", shown, ["A\n", "B\n", "C\n"]);
}

// Paused, as by Shift-@: until resumed, which another key does.
{
  const { c, v, shown } = make();
  v.write("A\nB\n");
  v.pause();
  check("paused says so", v.paused(), true);
  c.tick();
  check("paused: nothing more", shown, ["A\n"]);
  v.resume();
  check("resumed: not paused", v.paused(), false);
  check("resumed: the next", shown, ["A\n", "B\n"]);
}

// BREAK drops what is still to print, and what waited runs.
{
  const { c, v, shown } = make();
  let ran = 0;
  v.write("A\nB\nC\n");
  v.idle(() => (ran += 1));
  v.pause();
  v.flush();
  check("break: nothing more is shown", shown, ["A\n"]);
  check("break: idle", v.busy(), false);
  check("break: what waited runs", ran, 1);
  check("break: not paused after", v.paused(), false);
  c.tick();
  check("break: a stale wait shows nothing", shown, ["A\n"]);
  v.write("D\n");
  check("break: printing goes on after", shown, ["A\n", "D\n"]);
}

// What was typed is on the screen at once, as it was typed.
{
  const { v, shown } = make();
  v.write("      2+2\n", true);
  check("typed: at once", shown, ["      2+2\n"]);
  check("typed: not busy", v.busy(), false);
}

if (failed) {
  console.error(`check-video80: ${failed} failed`);
  process.exit(1);
}
console.log("check-video80: the screen prints a line at a time, held, paused and broken");
