// (A) '70's 3D view in four shadings, as console-3D's preview offers
// them: Flat, the model's colors unlit, as the view first drew it;
// Flat AO, with the ambient occlusion console-3D baked into the model;
// Lit, the model's own materials under a room's light, a key light
// and filmic tone mapping; and Lit AO, both. Buttons over the model
// choose one, remembered, Lit AO at first.

const at = new URL(import.meta.url).search;
const here = (path) => new URL(`${path}${at}`, import.meta.url).href;

const KEPT = "apl-2741-shading";
const SHADINGS = {
  flat: { label: "Flat", title: "Unlit colors, as the view first drew it", lit: false, ao: false },
  flatAO: { label: "Flat AO", title: "Unlit, with the baked ambient occlusion", lit: false, ao: true },
  lit: { label: "Lit", title: "The model's materials under a room's light", lit: true, ao: false },
  litAO: { label: "Lit AO", title: "Lit, with the baked ambient occlusion", lit: true, ao: true },
};

// The model under `root` given both materials, the room's light and the
// buttons in `host`; `draw` redraws after a change.
export async function shade2741(THREE, stage, root, host) {
  const { RoomEnvironment } = await import(here("./redistributed/three/addons/environments/RoomEnvironment.js"));
  const room = new THREE.PMREMGenerator(stage.renderer).fromScene(new RoomEnvironment(), 0.04).texture;
  const key = new THREE.DirectionalLight(0xffffff, 1.6);
  key.position.set(-0.6, 1.1, 0.9);
  stage.scene.add(key);
  const meshes = [];
  root.traverse((o) => {
    if (o.isMesh) meshes.push({ mesh: o, lit: o.material, flat: unlit(THREE, o.material) });
  });
  const apply = (name) => {
    const { lit, ao } = SHADINGS[name];
    for (const m of meshes) {
      m.mesh.material = lit ? m.lit : m.flat;
      m.mesh.material.aoMapIntensity = ao ? 1 : 0;
    }
    stage.scene.environment = lit ? room : null;
    key.visible = lit;
    stage.renderer.toneMapping = lit ? THREE.ACESFilmicToneMapping : THREE.NoToneMapping;
    stage.draw();
  };
  buttons(host, apply);
}

// An unlit copy of `m`, the baked occlusion with it.
function unlit(THREE, m) {
  return new THREE.MeshBasicMaterial({
    color: m.color, map: m.map, aoMap: m.aoMap, side: m.side,
    transparent: m.transparent, opacity: m.opacity, alphaTest: m.alphaTest,
  });
}

// The shadings as buttons in `host`, the one chosen pressed and kept.
function buttons(host, apply) {
  const bar = document.createElement("div");
  bar.className = "zoom shade";
  const pressed = {};
  const go = (name) => {
    apply(name);
    for (const [n, b] of Object.entries(pressed)) b.setAttribute("aria-pressed", String(n === name));
    try {
      localStorage.setItem(KEPT, name);
    } catch {
      // Not kept; this visit holds it.
    }
  };
  for (const [name, { label, title }] of Object.entries(SHADINGS)) {
    const button = document.createElement("button");
    Object.assign(button, { type: "button", textContent: label, title });
    button.addEventListener("click", () => go(name));
    bar.append(button);
    pressed[name] = button;
  }
  host.append(bar);
  let kept = null;
  try {
    kept = localStorage.getItem(KEPT);
  } catch {
    kept = null;
  }
  go(kept in SHADINGS ? kept : "litAO");
}
