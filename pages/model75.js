// (B) '75's 3D view: the owner's IBM 5100 (s5100-3D, MIT), drawn by
// three.js, the session on its screen as screen75.js draws it. The
// model's own materials are kept, lit, so the ambient occlusion baked
// into them shows.
//
// Loaded only when the 3D view is chosen: three.js is a megabyte.

// At the version this module was fetched at, as apl.js fetches.
const at = new URL(import.meta.url).search;
const here = (path) => new URL(`${path}${at}`, import.meta.url).href;

// The screen, by its material's name in the model. Its UVs run as
// glTF's do, the first row at the top, so the canvas is not flipped.
const GLASS = "5100 display screen";
// Each view, as stage3d.js frames it. The screen's center is near
// (-0.133, 0.141, 0.115), facing forward and tilted 8 degrees up.
const VIEWS = {
  closeup: { target: [-0.133, 0.141, 0.115], at: [0, 82, 0.16] },
  half: { target: [-0.05, 0.1, 0.165], at: [10, 60, 0.7] },
  full: { target: [0, 0.09, 0.055], at: [28, 60, 1.0] },
};
const TITLES = { closeup: "Face the screen, to read it", half: "The screen and the keyboard", full: "The whole 5100" };

// Build the view in `host`. What is returned shows the screen.
export async function model75(host) {
  const THREE = await import("three");
  const { GLTFLoader } = await import(here("./redistributed/three/addons/loaders/GLTFLoader.js"));
  const { stage, framed } = await import(here("./stage3d.js"));
  const { TEX, paint } = await import(here("./screen75.js"));
  const gltf = await new GLTFLoader().loadAsync(here("./machines/5100.glb"));
  await document.fonts?.load(`28px "APL385 Unicode"`).catch(() => {});
  const view = stage(THREE, host, "#8e959b");
  view.scene.add(gltf.scene);
  const crt = screenFor(THREE, gltf.scene, TEX);
  await framed(THREE, host, view, { views: VIEWS, near: 0.08, key: "apl-5100-camera", titles: TITLES, here });
  host.screen = crt.canvas;
  return {
    show(state) {
      paint(crt.g, state);
      crt.texture.needsUpdate = true;
      view.draw();
    },
  };
}

// The screen, found by its material, given a canvas for its texture
// and lit by it alone, as a screen glows.
function screenFor(THREE, root, TEX) {
  const canvas = document.createElement("canvas");
  canvas.width = TEX.width;
  canvas.height = TEX.height;
  const texture = new THREE.CanvasTexture(canvas);
  texture.flipY = false;
  texture.colorSpace = THREE.SRGBColorSpace;
  root.traverse((o) => {
    if (o.isMesh && o.material?.name === GLASS) o.material = new THREE.MeshBasicMaterial({ map: texture });
  });
  return { canvas, texture, g: canvas.getContext("2d") };
}
