// (E) '95's 3D view: the owner's IBM 3279 (console-3D, MIT), drawn by
// three.js, its screen showing the session. The page keeps the
// session's lines, the input and the graphics field AP 126 draws on;
// this draws them into a canvas that is the texture of the CRT's convex
// glass, as the 3279 Model 3 showed them: 32 rows of 80, input
// turquoise, output green, an error red, on black, or the graphics
// field over all of it while a picture is up.
//
// Loaded only when the 3D view is chosen: three.js is a megabyte.

// At the version this module was fetched at, as apl2.js fetches.
const at = new URL(import.meta.url).search;
const here = (path) => new URL(`${path}${at}`, import.meta.url).href;

// The screen's texture: 80 columns by 32 rows, its pixels in the
// glass's own proportions (295 mm by 266 mm in the model).
const TEX = { width: 1280, height: 1154, cols: 80, rows: 32, left: 40, top: 33, cell: 34.4 };
const INK = { in: "#46e8e0", out: "#3fdc5a", err: "#ff5050" };
// Each view: what it looks at, and from where -- the turn about the
// upright, the angle down from overhead and the distance, in degrees
// and meters, as console-3D's viewer gives a view. The screen's center
// is at (0, 0.33, 0.028), facing +Z.
const VIEWS = {
  screen: { target: [0, 0.33, 0.028], at: [0, 90, 0.52] },
  whole: { target: [0, 0.22, -0.02], at: [28, 66, 1.55] },
};
const VIEW = "sw-apl-3279-view";

// Build the view in `host`. What is returned shows the screen.
export async function model3279(host) {
  const THREE = await import("three");
  const { GLTFLoader } = await import(here("./redistributed/three/addons/loaders/GLTFLoader.js"));
  const { OrbitControls } = await import(here("./redistributed/three/addons/controls/OrbitControls.js"));
  const gltf = await new GLTFLoader().loadAsync(here("./machines/3279.glb"));
  await document.fonts?.load(`28px "APL385 Unicode"`).catch(() => {});
  const stage = stageFor(THREE, host);
  stage.scene.add(gltf.scene);
  const crt = screenFor(THREE, gltf.scene, stage.renderer);
  const controls = new OrbitControls(stage.camera, stage.renderer.domElement);
  controls.addEventListener("change", stage.draw);
  controls.minDistance = 0.15;
  controls.maxDistance = 3;
  views(THREE, host, stage, controls);
  return {
    // The screen as `state` has it: { rows, input, caret, graphics },
    // the last the page's graphics canvas while a picture is up.
    show(state) {
      crt.paint(state);
      stage.draw();
    },
    resize: stage.resize,
    canvas: crt.canvas,
  };
}

// The renderer, scene, camera and lights in `host`, drawn on demand.
function stageFor(THREE, host) {
  const renderer = new THREE.WebGLRenderer({ antialias: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  host.append(renderer.domElement);
  const scene = new THREE.Scene();
  scene.background = new THREE.Color("#23262a");
  scene.add(new THREE.HemisphereLight(0xffffff, 0x3a3f45, 2.2));
  const sun = new THREE.DirectionalLight(0xffffff, 1.6);
  sun.position.set(0.8, 1.6, 1.4);
  scene.add(sun);
  const camera = new THREE.PerspectiveCamera(35, 1, 0.01, 20);
  let queued = false;
  const draw = () => {
    if (queued) return;
    queued = true;
    requestAnimationFrame(() => {
      queued = false;
      renderer.render(scene, camera);
    });
  };
  const resize = () => {
    const { clientWidth: w, clientHeight: h } = host;
    if (!w || !h) return;
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    renderer.setSize(w, h, false);
    draw();
  };
  new ResizeObserver(resize).observe(host);
  return { renderer, scene, camera, draw, resize };
}

// The CRT's glass, found by its material, given a canvas for its
// texture and lit by it alone, as a screen glows. The glass's UVs run
// as glTF's do, the first row at the top, so the canvas is not flipped.
function screenFor(THREE, root, renderer) {
  const canvas = document.createElement("canvas");
  canvas.width = TEX.width;
  canvas.height = TEX.height;
  const texture = new THREE.CanvasTexture(canvas);
  texture.flipY = false;
  texture.colorSpace = THREE.SRGBColorSpace;
  texture.anisotropy = renderer.capabilities.getMaxAnisotropy();
  let glass = null;
  root.traverse((o) => {
    if (o.isMesh && o.material?.name === "3279 graphics screen") glass = o;
  });
  if (glass) glass.material = new THREE.MeshBasicMaterial({ map: texture });
  const g = canvas.getContext("2d");
  return {
    canvas,
    paint(state) {
      g.fillStyle = "#000";
      g.fillRect(0, 0, canvas.width, canvas.height);
      if (state.graphics) g.drawImage(state.graphics, 0, 0, canvas.width, canvas.height);
      else text(g, state);
      texture.needsUpdate = true;
    },
  };
}

// The session's rows, the input on the last, and the cursor under the
// character it is at.
function text(g, { rows, input, caret }) {
  const { left, top, cell, cols } = TEX;
  const width = (TEX.width - 2 * left) / cols;
  g.font = `${Math.round(cell * 0.8)}px "APL385 Unicode", monospace`;
  g.textBaseline = "top";
  const shown = rows.slice(-(TEX.rows - 1));
  const at = (k) => top + (TEX.rows - 1 - shown.length + k) * cell;
  const line = (s, y, ink) => {
    g.fillStyle = ink;
    [...s].slice(0, cols).forEach((c, i) => g.fillText(c, left + i * width, y));
  };
  shown.forEach((row, k) => line(row.text, at(k), INK[row.kind] ?? INK.out));
  const y = top + (TEX.rows - 1) * cell;
  line(input, y, INK.in);
  g.fillStyle = "#f0f0f0";
  g.fillRect(left + Math.min(caret, cols - 1) * width, y + cell * 0.86, width, cell * 0.1);
}

// The views, the one chosen kept between visits, and the buttons that
// choose them or move nearer and farther.
function views(THREE, host, stage, controls) {
  const bar = document.createElement("div");
  bar.className = "zoom";
  const look = (name) => {
    const { target, at } = VIEWS[name] ?? VIEWS.screen;
    const [theta, phi, r] = at.map((v, i) => (i < 2 ? THREE.MathUtils.degToRad(v) : v));
    controls.target.set(...target);
    stage.camera.position.set(
      target[0] + r * Math.sin(phi) * Math.sin(theta),
      target[1] + r * Math.cos(phi),
      target[2] + r * Math.sin(phi) * Math.cos(theta),
    );
    controls.update();
    for (const b of bar.querySelectorAll("[data-view]")) b.setAttribute("aria-pressed", String(b.dataset.view === name));
    try { localStorage.setItem(VIEW, name); } catch { /* this visit holds it */ }
  };
  const zoom = (by) => {
    const away = stage.camera.position.clone().sub(controls.target).multiplyScalar(by);
    stage.camera.position.copy(controls.target).add(away);
    controls.update();
  };
  const add = (label, title, act, view) => {
    const button = document.createElement("button");
    Object.assign(button, { type: "button", textContent: label, title });
    if (view) button.dataset.view = view;
    button.addEventListener("click", act);
    bar.append(button);
  };
  add("Screen", "Face the screen, to read it", () => look("screen"), "screen");
  add("Whole", "The whole 3279, its keyboard too", () => look("whole"), "whole");
  add("+", "Closer", () => zoom(0.75));
  add("−", "Farther", () => zoom(1 / 0.75));
  host.append(bar);
  let kept = null;
  try { kept = localStorage.getItem(VIEW); } catch { /* none kept */ }
  look(kept in VIEWS ? kept : "screen");
}
