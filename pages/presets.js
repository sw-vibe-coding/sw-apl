// The preset views over a machine in 3D, the same on every page:
// Closeup, to read what the machine shows; Half, more of it; Full, the
// whole machine; and closer and farther in whichever is shown, for a
// reader without a wheel or a pinch. The view chosen is remembered
// for each machine, Closeup at first. The wheel, a pinch and a drag do
// the same through the controls.

const PRESETS = [["closeup", "Closeup"], ["half", "Half"], ["full", "Full"]];

// The bar in `host`: `look(name)` frames a preset, `camera` and
// `controls` are moved for + and −, `key` keeps the choice, and
// `titles` says what each preset shows.
export function presets(host, { look, camera, controls, key, titles }) {
  const bar = document.createElement("div");
  bar.className = "zoom";
  const pressed = {};
  const go = (name) => {
    look(name);
    for (const [n, b] of Object.entries(pressed)) b.setAttribute("aria-pressed", String(n === name));
    try {
      localStorage.setItem(key, name);
    } catch {
      // Not kept; this visit holds it.
    }
  };
  const zoom = (by) => {
    const away = camera.position.clone().sub(controls.target).multiplyScalar(by);
    camera.position.copy(controls.target).add(away);
    controls.update();
  };
  const add = (label, title, act) => {
    const button = document.createElement("button");
    Object.assign(button, { type: "button", textContent: label, title });
    button.addEventListener("click", act);
    bar.append(button);
    return button;
  };
  for (const [name, label] of PRESETS) pressed[name] = add(label, titles[name], () => go(name));
  add("+", "Closer", () => zoom(0.7));
  add("−", "Farther", () => zoom(1 / 0.7));
  host.append(bar);
  let kept = null;
  try {
    kept = localStorage.getItem(key);
  } catch {
    kept = null;
  }
  go(kept in pressed ? kept : "closeup");
}
