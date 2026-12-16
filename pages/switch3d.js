// A machine's two views, for (B)'s 5100 and (C)'s TRS-80: 2D, the
// page's own picture of it with the screen in its glass (crt.js), and
// 3D, the owner's model of the machine, the screen drawn on it. A
// button in the bar switches them and the choice is remembered. The
// 3D view is loaded the first time it is chosen.
//
// The 2D screen goes on holding the session in 3D, out of sight:
// what the 3D screen draws is read from it.

const at = new URL(import.meta.url).search;

// The views, the 3D one before `beside`, with their button in `bar`.
// `machine` names the model's module and the screen's (model80 and
// screen80, say), the elements the screen is read from, where the
// choice is kept, and the button's titles.
export function views(bar, beside, machine) {
  const host = document.createElement("div");
  host.id = "model";
  host.hidden = true;
  beside.before(host);
  const button = document.createElement("button");
  Object.assign(button, { type: "button", id: "view3d" });
  bar.append(button);
  let model = null;
  let loading = null;
  const draw = () => model?.show(model.read(...machine.from));
  const show = (three) => {
    document.body.classList.toggle("model3d", three);
    host.hidden = !three;
    button.textContent = three ? "2D" : "3D";
    button.title = three ? machine.two : machine.three;
    keep(machine.key, three ? "3d" : "2d");
    if (three) loading ??= load(host, machine).then((m) => { model = m; draw(); }, (e) => fail(host, e));
  };
  button.addEventListener("click", () => show(host.hidden));
  const watch = { subtree: true, childList: true, characterData: true, attributes: true };
  for (const el of machine.from) new MutationObserver(draw).observe(el, watch);
  // 3D unless 2D was chosen last time.
  show(kept(machine.key) !== "2d");
}

// The model, and the screen's reader with it.
async function load(host, { model, screen }) {
  const [built, { shown }] = await Promise.all([import(`./${model}.js${at}`), import(`./${screen}.js${at}`)]);
  const m = await built[model](host);
  return { show: m.show, read: shown };
}

function fail(host, e) {
  host.textContent = `The 3D view could not be shown here: ${e.message}`;
}

function keep(key, value) {
  try {
    localStorage.setItem(key, value);
  } catch {
    // Not kept; this visit holds it.
  }
}

function kept(key) {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}
