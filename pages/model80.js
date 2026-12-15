// (C) '80's 3D view: the owner's TRS-80 Model I (console-3D, MIT),
// drawn by three.js, the session on its monitor's screen as
// screen80.js draws it. The model's own materials are kept, lit, so
// the ambient occlusion baked into them shows.
//
// Loaded only when the 3D view is chosen: three.js is a megabyte.

// At the version this module was fetched at, as apl.js fetches.
const at = new URL(import.meta.url).search;
const here = (path) => new URL(`${path}${at}`, import.meta.url).href;

// The CRT's face, by its material's name in the model.
const GLASS = "unpowered gray CRT phosphor";
// Each view: what it looks at, and from where -- the turn about the
// upright, the angle down from overhead and the distance, in degrees
// and meters, as console-3D's viewer gives a view. The screen's center
// is near (-0.039, 0.277, 0.023), facing +Z.
const VIEWS = {
  closeup: { target: [-0.039, 0.277, 0.023], at: [0, 90, 0.3] },
  half: { target: [-0.06, 0.18, 0.12], at: [10, 66, 0.95] },
  full: { target: [0, 0.14, 0.02], at: [28, 64, 1.35] },
};
const VIEW = "apl-trs80-camera";

// Build the view in `host`. What is returned shows the screen.
export async function model80(host) {
  const THREE = await import("three");
  const { GLTFLoader } = await import(here("./redistributed/three/addons/loaders/GLTFLoader.js"));
  const { OrbitControls } = await import(here("./redistributed/three/addons/controls/OrbitControls.js"));
  const { TEX, paint } = await import(here("./screen80.js"));
  const gltf = await new GLTFLoader().loadAsync(here("./machines/trs80.glb"));
  await document.fonts?.load(`700 24px JuliaMono`).catch(() => {});
  const stage = stageFor(THREE, host);
  stage.scene.add(gltf.scene);
  const crt = screenFor(THREE, gltf.scene, TEX);
  const controls = new OrbitControls(stage.camera, stage.renderer.domElement);
  controls.addEventListener("change", stage.draw);
  controls.minDistance = 0.12;
  controls.maxDistance = 3;
  const { presets } = await import(here("./presets.js"));
  views(THREE, host, stage, controls, presets);
  host.screen = crt.canvas;
  return {
    show(state) {
      paint(crt.g, state);
      crt.texture.needsUpdate = true;
      stage.draw();
    },
  };
}

// The renderer, scene, camera and lights in `host`, drawn on demand.
function stageFor(THREE, host) {
  const renderer = new THREE.WebGLRenderer({ antialias: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  host.append(renderer.domElement);
  const scene = new THREE.Scene();
  scene.background = new THREE.Color("#22292c");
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
  new ResizeObserver(() => {
    const { clientWidth: w, clientHeight: h } = host;
    if (!w || !h) return;
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    renderer.setSize(w, h, false);
    draw();
  }).observe(host);
  return { renderer, scene, camera, draw };
}

// The CRT's face, found by its material, given a canvas for its
// texture and lit by it alone, as a screen glows. The model's UVs on
// it are each face's own, so the canvas is laid flat across the face
// from the front: left to right, bottom to top.
function screenFor(THREE, root, TEX) {
  const canvas = document.createElement("canvas");
  canvas.width = TEX.width;
  canvas.height = TEX.height;
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  let glass = null;
  root.traverse((o) => {
    if (o.isMesh && o.material?.name === GLASS) glass = o;
  });
  if (glass) {
    flat(THREE, glass.geometry);
    glass.material = new THREE.MeshBasicMaterial({ map: texture });
  }
  return { canvas, texture, g: canvas.getContext("2d") };
}

// UVs for `geometry` from its x and y, filling its bounds.
function flat(THREE, geometry) {
  geometry.computeBoundingBox();
  const { min, max } = geometry.boundingBox;
  const pos = geometry.attributes.position;
  const uv = new Float32Array(pos.count * 2);
  for (let k = 0; k < pos.count; k++) {
    uv[2 * k] = (pos.getX(k) - min.x) / (max.x - min.x);
    uv[2 * k + 1] = (pos.getY(k) - min.y) / (max.y - min.y);
  }
  geometry.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
}

// The views, framed as each preset asks.
function views(THREE, host, stage, controls, presets) {
  const look = (name) => {
    const { target, at } = VIEWS[name] ?? VIEWS.closeup;
    const [theta, phi, r] = at.map((v, i) => (i < 2 ? THREE.MathUtils.degToRad(v) : v));
    controls.target.set(...target);
    stage.camera.position.set(
      target[0] + r * Math.sin(phi) * Math.sin(theta),
      target[1] + r * Math.cos(phi),
      target[2] + r * Math.sin(phi) * Math.cos(theta),
    );
    controls.update();
  };
  presets(host, {
    look,
    camera: stage.camera,
    controls,
    key: VIEW,
    titles: { closeup: "Face the screen, to read it", half: "The monitor and the keyboard", full: "The whole TRS-80" },
  });
}
