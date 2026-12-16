// (D) '83's 3D view: the owner's IBM PC with both displays
// (console-3D, MIT), drawn by three.js: the session on the left, the
// monochrome display, as screen83.js draws it, and the color
// display's frame on the right. The model's own materials are kept,
// lit, so the ambient occlusion baked into them shows.
//
// Loaded only when the 3D view is chosen: three.js is a megabyte.

// At the version this module was fetched at, as apl.js fetches.
const at = new URL(import.meta.url).search;
const here = (path) => new URL(`${path}${at}`, import.meta.url).href;

// The screens, by their materials' names in the model. Their UVs run
// as glTF's do, the first row at the top, so no canvas is flipped.
const MONO = "left APL monitor green phosphor";
const COLOR = "right graphics monitor green phosphor";
// Each view, as stage3d.js frames it. The monochrome screen's center
// is near (-0.034, 0.304, 0.097), facing +Z; the color one's near
// (0.467, 0.159, 0.077), turned 10 degrees toward it.
const VIEWS = {
  closeup: { target: [-0.034, 0.304, 0.097], at: [0, 90, 0.4] },
  half: { target: [0.2, 0.2, 0.12], at: [0, 72, 1.25] },
  full: { target: [0.2, 0.17, 0.02], at: [24, 62, 1.75] },
};
const TITLES = {
  closeup: "Face the monochrome screen, to read it",
  half: "Both screens and the keyboard",
  full: "The whole PC",
};

// Build the view in `host`. What is returned shows the screens.
export async function model83(host) {
  const THREE = await import("three");
  const { GLTFLoader } = await import(here("./redistributed/three/addons/loaders/GLTFLoader.js"));
  const { stage, framed } = await import(here("./stage3d.js"));
  const { TEX, paint } = await import(here("./screen83.js"));
  const gltf = await new GLTFLoader().loadAsync(here("./machines/pcdual.glb"));
  await document.fonts?.load(`28px "APL385 Unicode"`).catch(() => {});
  const view = stage(THREE, host, "#262b31");
  view.scene.add(gltf.scene);
  const mono = screenFor(THREE, gltf.scene, MONO, canvasOf(TEX));
  let color = null;
  await framed(THREE, host, view, { views: VIEWS, near: 0.12, key: "apl-pc-camera", titles: TITLES, here });
  host.screen = mono.image;
  return {
    show(state) {
      paint(mono.image.getContext("2d"), state);
      mono.needsUpdate = true;
      color ??= state.frame && screenFor(THREE, gltf.scene, COLOR, state.frame, THREE.NearestFilter);
      if (color) color.needsUpdate = true;
      // What the color screen has drawn, for a check to read.
      host.dataset.painted = state.frame?.dataset.painted ?? "";
      view.draw();
    },
  };
}

// A canvas the size `tex` gives.
function canvasOf(tex) {
  const canvas = document.createElement("canvas");
  canvas.width = tex.width;
  canvas.height = tex.height;
  return canvas;
}

// The screen whose material is `name`, given `canvas` as its texture
// and lit by it alone, as a screen glows. What is returned is the
// texture.
function screenFor(THREE, root, name, canvas, filter = THREE.LinearFilter) {
  const texture = new THREE.CanvasTexture(canvas);
  texture.flipY = false;
  texture.colorSpace = THREE.SRGBColorSpace;
  texture.magFilter = filter;
  root.traverse((o) => {
    if (o.isMesh && o.material?.name === name) o.material = new THREE.MeshBasicMaterial({ map: texture });
  });
  return texture;
}
