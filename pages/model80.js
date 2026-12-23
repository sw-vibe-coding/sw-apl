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
// Each view, as stage3d.js frames it. The screen's center is near
// (-0.031, 0.258, 0.05), facing +Z.
const VIEWS = {
  closeup: { target: [-0.031, 0.258, 0.05], at: [0, 90, 0.3] },
  half: { target: [-0.052, 0.17, 0.147], at: [10, 66, 1.05] },
  full: { target: [0.008, 0.121, 0.047], at: [28, 64, 1.35] },
};
const TITLES = { closeup: "Face the screen, to read it", half: "The monitor and the keyboard", full: "The whole TRS-80" };

// Build the view in `host`. What is returned shows the screen.
export async function model80(host) {
  const THREE = await import("three");
  const { GLTFLoader } = await import(here("./redistributed/three/addons/loaders/GLTFLoader.js"));
  const { stage, framed } = await import(here("./stage3d.js"));
  const { TEX, paint } = await import(here("./screen80.js"));
  const gltf = await new GLTFLoader().loadAsync(here("./machines/trs80.glb"));
  await document.fonts?.load(`700 24px JuliaMono`).catch(() => {});
  const view = stage(THREE, host, "#22292c");
  view.scene.add(gltf.scene);
  const crt = screenFor(THREE, gltf.scene, TEX);
  await framed(THREE, host, view, { views: VIEWS, near: 0.12, key: "apl-trs80-camera", titles: TITLES, here });
  host.screen = crt.canvas;
  return {
    show(state) {
      paint(crt.g, state);
      crt.texture.needsUpdate = true;
      view.draw();
    },
  };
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
