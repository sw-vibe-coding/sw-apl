// What the machines whose screen shows the session share in 3D --
// (B)'s 5100 and (C)'s TRS-80: a stage drawn on demand, and the
// preset views framed from a table, as console-3D's viewer gives a
// view.

// The renderer, scene, camera and lights in `host`, drawn on demand,
// the room's color `background`.
export function stage(THREE, host, background) {
  const renderer = new THREE.WebGLRenderer({ antialias: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  host.append(renderer.domElement);
  const scene = new THREE.Scene();
  scene.background = new THREE.Color(background);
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
  new ResizeObserver(() => sized(host, renderer, camera, draw)).observe(host);
  return { renderer, scene, camera, draw };
}

// Fit the drawing to `host` as it is now.
function sized(host, renderer, camera, draw) {
  const { clientWidth: w, clientHeight: h } = host;
  if (!w || !h) return;
  camera.aspect = w / h;
  camera.updateProjectionMatrix();
  renderer.setSize(w, h, false);
  draw();
}

// The orbit controls over `stage`, nearest `near`, and the presets'
// bar in `host`: each of `views` names what it looks at and from where
// -- the turn about the upright, the angle down from overhead and the
// distance, in degrees and meters. `key` keeps the choice; `titles`
// says what each shows.
export async function framed(THREE, host, stage, { views, near, key, titles, here }) {
  const { OrbitControls } = await import(here("./redistributed/three/addons/controls/OrbitControls.js"));
  const { presets } = await import(here("./presets.js"));
  const controls = new OrbitControls(stage.camera, stage.renderer.domElement);
  controls.addEventListener("change", stage.draw);
  controls.minDistance = near;
  controls.maxDistance = 3;
  const look = (name) => {
    const { target, at } = views[name] ?? views.closeup;
    const [theta, phi, r] = at.map((v, i) => (i < 2 ? THREE.MathUtils.degToRad(v) : v));
    controls.target.set(...target);
    stage.camera.position.set(
      target[0] + r * Math.sin(phi) * Math.sin(theta),
      target[1] + r * Math.cos(phi),
      target[2] + r * Math.sin(phi) * Math.cos(theta),
    );
    controls.update();
  };
  presets(host, { look, camera: stage.camera, controls, key, titles });
}
