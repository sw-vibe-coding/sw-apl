// (C) '80's two views of the TRS-80: 2D, the owner's render of its
// monitor with the screen in its glass (crt.js), and 3D, the owner's
// model of the whole machine, the screen drawn on its CRT
// (model80.js). A button in the bar switches them and the choice is
// remembered. The 3D view is loaded the first time it is chosen.
//
// The 2D screen goes on holding the session in 3D, out of sight:
// what the 3D screen draws is read from it.

const at = new URL(import.meta.url).search;
const KEPT = "apl-trs80-view";

// The views, the 3D one beside `room`, with their button in `bar`.
export function views(bar, room, paper) {
  const host = document.createElement("div");
  host.id = "model";
  host.hidden = true;
  room.before(host);
  const button = document.createElement("button");
  button.type = "button";
  bar.append(button);
  let model = null;
  let loading = null;
  const draw = () => model?.show(model.read(paper));
  const show = (three) => {
    document.body.classList.toggle("model3d", three);
    host.hidden = !three;
    button.textContent = three ? "2D" : "3D";
    button.title = three ? "The monitor alone" : "The TRS-80, in 3D";
    keep(three ? "3d" : "2d");
    if (three) loading ??= load(host).then((m) => { model = m; draw(); }, (e) => fail(host, e));
  };
  button.addEventListener("click", () => show(host.hidden));
  new MutationObserver(draw).observe(paper, { subtree: true, childList: true, characterData: true });
  // 3D unless 2D was chosen last time.
  show(kept() !== "2d");
}

// The model, and the screen's reader with it.
async function load(host) {
  const [{ model80 }, { shown }] = await Promise.all([import(`./model80.js${at}`), import(`./screen80.js${at}`)]);
  const m = await model80(host);
  return { show: m.show, read: shown };
}

function fail(host, e) {
  host.textContent = `The 3D view could not be shown here: ${e.message}`;
}

function keep(value) {
  try {
    localStorage.setItem(KEPT, value);
  } catch {
    // Not kept; this visit holds it.
  }
}

function kept() {
  try {
    return localStorage.getItem(KEPT);
  } catch {
    return null;
  }
}
