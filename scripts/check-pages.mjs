// The browser demo, checked in a browser.
//
// The page, the worker and the WebAssembly are one thing served as
// three files, and a browser caches them separately. What this
// checks is what that costs: a visitor holding an older copy of one
// of them must still get a session, or must be told plainly why not
// -- never a prompt that silently ignores typing.
//
// It is not part of `just test`: it needs a browser, and a checkout
// without one should still be able to run the suite. `just
// check-pages` runs it, and says what to install if it cannot.
//
//   npm install playwright-core      (uses the Chrome already here)
//
// Usage: node scripts/check-pages.mjs [pages-dir]

import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { extname, join, normalize } from 'node:path';
import process from 'node:process';

const ROOT = process.argv[2] ?? 'pages';

// A GitHub project page is served from /<repo>/, never from the
// root. Every URL the page and the worker fetch has to be relative
// for that to work, and the service worker's scope has to cover
// them -- so the checks run under a prefix as well as at the root.
const PREFIX = '/sw-apl/';

const TYPES = {
  '.json': 'application/json',
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.mjs': 'text/javascript',
  '.wasm': 'application/wasm',
  '.svg': 'image/svg+xml',
  '.webp': 'image/webp',
  '.txt': 'text/plain',
  '.ts': 'text/plain',
};

// A static host, as plain as the one the demo is published on.
//
// `serving` is what a visitor's browser has rather than what the
// checkout holds: put a path in it and that is what is served, which
// is how an older cached file is imitated. It has to be done here
// and not with the browser's own interception, because a worker's
// script is fetched by the browser and not by the page.
const serving = new Map();

// `isolated` sends the two headers a real static host will not, as
// `just pages-serve` does. The default is without them, because that
// is what a published demo faces and what the service worker is for.
const ISOLATION = {
  'cross-origin-opener-policy': 'same-origin',
  'cross-origin-embedder-policy': 'require-corp',
  'cross-origin-resource-policy': 'cross-origin',
};

function host(dir, isolated = false, prefix = '/') {
  const extra = isolated ? ISOLATION : {};
  const server = createServer(async (req, res) => {
    let path = normalize(new URL(req.url, 'http://x').pathname);
    if (prefix !== '/') {
      if (!path.startsWith(prefix)) return res.writeHead(404).end('not found');
      path = path.slice(prefix.length - 1) || '/';
    }
    const held = serving.get(path);
    if (held !== undefined) {
      const type = path.endsWith('.json') ? 'application/json' : 'text/javascript';
      res.writeHead(200, { 'content-type': type, ...extra });
      return res.end(held);
    }
    const file = join(dir, path.endsWith('/') ? `${path}index.html` : path);
    try {
      const body = await readFile(file);
      res.writeHead(200, {
        'content-type': TYPES[extname(file)] ?? 'application/octet-stream',
        // A static host of a library, as GitHub Pages and raw GitHub
        // answer: any origin may fetch it.
        'access-control-allow-origin': '*',
        ...extra,
      });
      res.end(body);
    } catch {
      res.writeHead(404).end('not found');
    }
  });
  return new Promise((ok) => server.listen(0, '127.0.0.1', () => ok(server)));
}

let chromium;
try {
  ({ chromium } = await import('playwright-core'));
} catch {
  console.log('check-pages: playwright-core is not installed; skipping.');
  console.log('check-pages:   npm install playwright-core');
  process.exit(0);
}

const CHROME = process.env.CHROME_PATH
  ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';

// The published page names its libraries in libraries.json, which
// reaches GitHub; the checks here stand a local one in for it, and
// none at all except where a library is what is checked.
serving.set('/libraries.json', '[]');

// A check that cannot finish is a failure, not a wait: whatever
// hangs -- a navigation that never loads, a page that never answers --
// ends the run, and says so, after fifteen minutes.
setTimeout(() => {
  console.log('check-pages: timed out after 15 minutes; a check hung');
  process.exit(1);
}, 15 * 60 * 1000).unref();

const server = await host(ROOT);
const home = `http://127.0.0.1:${server.address().port}/`;
const url = `${home}demo.html`;
const browser = await chromium.launch({ executablePath: CHROME, headless: true });

// Every visit prints (A) at once, as Fast does: these checks are of
// what is printed, and a 2741 at 15 a second would keep them waiting.
// Check 17 watches the pacing itself, in a context without this.
const fastContext = async (options) => {
  const made = await browser.newContext(options);
  await made.addInitScript(() => {
    try { localStorage.setItem('apl-2741-fast', 'on'); } catch { /* none kept */ }
  });
  return made;
};

let failed = 0;
const check = (name, ok, saw) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${ok ? '' : `\n       saw: ${saw}`}`);
  if (!ok) failed += 1;
};

// Wait until the page is either taking typing or has said why not.
async function settle(page, seconds = 20) {
  // (A) opens on a card that starts the 2741; these checks start it
  // silently.
  if (await page.evaluate(() => !!document.getElementById('start')).catch(() => false)) {
    await page.click('#start button:last-of-type').catch(() => {});
  }
  for (let i = 0; i < seconds * 4; i++) {
    // A page that is not sw-apl at all -- the browser's own error
    // page, or one torn down by a navigation -- is not settled yet.
    const done = await page.evaluate(() => {
      const line = document.getElementById('line');
      return !line.classList.contains('waiting')
        || document.getElementById('paper').textContent.trim().length > 0;
    }).catch(() => false);
    if (done) return;
    await page.waitForTimeout(250);
  }
}

async function visit() {
  const page = await (await fastContext()).newPage();
  await page.goto(url, { waitUntil: 'load' });
  await page.waitForTimeout(3000); // the isolation worker installs and reloads
  await settle(page);
  // The page itself, not the machine in 3D: (B), which a first visit
  // opens in, starts on its 5100 model; its own checks are with (B)'s.
  if (await page.evaluate(() => document.body.classList.contains('model3d'))) {
    await page.click('#view3d');
    await page.waitForTimeout(300);
  }
  return page;
}

// A first visit in one mode, by the address the timeline links to.
async function visitIn(mode) {
  const page = await (await fastContext()).newPage();
  await page.goto(`${url}?mode=${mode}`, { waitUntil: 'load' });
  await page.waitForTimeout(3000);
  await settle(page);
  return page;
}

// Type `text` and Enter, as a paste is typed, and go on at once.
async function enterNow(page, text) {
  await page.evaluate((t) => {
    const data = new DataTransfer();
    data.setData('text', t);
    dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }));
    dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
  }, text);
}

// Type `text` and Enter, and wait for the answer: at least 900ms, and
// in (C), whose screen prints a line at a time, until it takes typing
// again.
async function send(page, text) {
  await enterNow(page, text);
  await page.waitForTimeout(900);
  for (let i = 0; i < 40 && !(await typing(page).catch(() => true)); i++) {
    await page.waitForTimeout(250);
  }
}

const paper = (page) => page.evaluate(() => document.getElementById('paper').textContent);
const typing = (page) => page.evaluate(() =>
  !document.getElementById('line').classList.contains('waiting'));

// 1. A first visit: the session starts and the shipped library is there.
{
  const page = await visit();
  check('a first visit takes typing', await typing(page), 'the prompt never came');
  await send(page, ')LIB 1');
  const shown = await paper(page);
  check('library 1 lists what sw-apl ships',
    ['BIRDS', 'EDIT', 'LEARN', 'LIFE', 'RACE'].every((n) => shown.includes(n)), JSON.stringify(shown.slice(-120)));
  // LEARN, the introduction, starts where a newcomer starts.
  await send(page, ')LOAD 1 LEARN');
  await send(page, 'START');
  check('LEARN loads and its first lesson shows',
    (await paper(page)).includes('LESSON 1: WHERE YOU ARE'), JSON.stringify((await paper(page)).slice(-160)));
  // BIRDS is baked into the bundle like the rest, a file for each
  // mode. The page opens in (B), whose BIRDS reaches any function by
  // execute: the Mockingbird sings its own name, and the Sage recurses
  // without one. (A)'s flies over its tables of primitives.
  await send(page, ')LOAD 1 BIRDS');
  await send(page, "M 'SHOUT'");
  check("(B)'s BIRDS loads in the browser and its birds fly",
    (await paper(page)).trim().endsWith('SHOUT!'), JSON.stringify((await paper(page)).slice(-60)));
  const inA = await visitIn('A');
  await send(inA, ')LOAD 1 BIRDS');
  await send(inA, "'+⌽' S ⍳5");
  check("and (A)'s, the Starling reaching DYAD by dynamic scope",
    (await paper(inA)).trim().endsWith('6 6 6 6 6'), JSON.stringify((await paper(inA)).slice(-60)));
  await inA.context().close();

  // TTTML, (B)'s alone: it loads trained and plays a game, reading
  // each move with quad as a 5110 did. A fork left open, it takes.
  await send(page, ')LOAD 1 TTTML');
  await send(page, 'PLAY 2');
  for (const move of ['2', '6', '9']) await send(page, move);
  check('TTTML loads in (B) and plays a game to its end',
    (await paper(page)).trim().endsWith('I WIN.'), JSON.stringify((await paper(page)).slice(-120)));

  // Output appears as it is written: TRAIN's first progress line is on
  // the paper while TRAIN is still running.
  await page.evaluate(() => {
    const data = new DataTransfer();
    data.setData('text', 'X←TRAIN 3000');
    dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }));
    dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
  });
  let early = false;
  for (let i = 0; i < 240 && !early; i++) {
    await page.waitForTimeout(250);
    early = (await paper(page)).includes('GAMES 1000') && !(await typing(page));
  }
  check('a long statement shows its output while it runs', early,
    JSON.stringify((await paper(page)).slice(-120)));
  await page.context().close();
}

// 2. A returning visit holding the worker from an older bundle. This
//    is the bug: start() gained an argument, the cached worker does
//    not pass it, and the page showed a prompt that did nothing.
{
  const stale = `import init, { start } from "./wasm/apl_wasm.js";
self.onmessage = async (event) => { self.onmessage = null; await init(); start(event.data); };`;
  serving.set('/worker.js', stale);
  const page = await visit();
  check('a worker from an older bundle still starts a session',
    await typing(page), JSON.stringify((await paper(page)).slice(-200)));
  await send(page, ')LIB 1');
  const shown = await paper(page);
  check('and that session answers',
    ['EDIT', 'LIFE', 'RACE'].every((n) => shown.includes(n)), JSON.stringify(shown.slice(-200)));
  await page.context().close();
  serving.delete('/worker.js');
}

// 3. A worker that never answers at all. Whatever is left unpaired
//    must say so on the paper rather than looking like a slow load.
{
  serving.set('/worker.js', 'self.onmessage = () => {};');
  const page = await visit();
  await page.waitForTimeout(12000);
  const said = await paper(page);
  check('a session that never starts says so', said.trim().length > 0, '(the paper stayed blank)');
  check('and says what to do about it', /SITE DATA|RELOAD/i.test(said), JSON.stringify(said.slice(-200)));
  await page.context().close();
  serving.delete('/worker.js');
}

// 4. The board: a reader with no APL keyboard, and no keyboard at
//    all. Entering a glyph by tapping is the whole point of it.
{
  const page = await visit();
  await page.setViewportSize({ width: 390, height: 844 }); // a phone
  await page.click('#show-board');
  check('the board is drawn from the keymap',
    (await page.locator('#board .key').count()) > 40, 'too few keys');
  check('it is the 2741 picture, drawn inline, with a hit region per key',
    (await page.locator('#board .picture .face-shifted').count()) === 44
      && (await page.locator('#board .hit:not(.wide)').count()) === 45,
    `${await page.locator('#board .hit:not(.wide)').count()} hit regions`);

  // The face a key sends is drawn boldly and the other dimmed; Caps
  // Lock is lit in APL and dim in ABC, and switches between them.
  const faces = () => page.evaluate(() => {
    const op = (sel) => Number(getComputedStyle(document.querySelector(sel)).opacity);
    return {
      mode: document.getElementById('board').dataset.mode,
      shifted: op('#board .face-shifted'), normal: op('#board .face-normal'),
      caps: getComputedStyle(document.querySelector('#board .caps-lock-face')).fill,
      capsOpacity: op('#board .caps-lock-edge'),
    };
  });
  const apl = await faces();
  check('in APL the glyphs are bold and the letters dim',
    apl.mode === 'apl' && apl.shifted === 1 && apl.normal < 0.5, JSON.stringify(apl));
  check('and Caps Lock is lit', apl.caps === 'rgb(245, 179, 1)', apl.caps);
  await page.click('#board .hit.caps');
  await page.waitForTimeout(250);
  const abc = await faces();
  check('Caps Lock switches to ABC', abc.mode === 'abc', abc.mode);
  check('where the letters are bold and the glyphs dim',
    abc.normal === 1 && abc.shifted < 0.5, JSON.stringify(abc));
  check('and Caps Lock is dim', abc.capsOpacity < 1 && abc.caps !== 'rgb(245, 179, 1)', JSON.stringify(abc));
  await page.click('#board .hit.caps');
  await page.waitForTimeout(250);
  check('and switches back', (await faces()).mode === 'apl', 'it did not');

  // Tab and the Shifts do nothing, so they look inert in either mode.
  const inert = () => page.evaluate(() => [...document.querySelectorAll('#board .inert')]
    .map((el) => Number(getComputedStyle(el).opacity)));
  const inApl = await inert();
  await page.click('#board .hit.caps');
  await page.waitForTimeout(250);
  const inAbc = await inert();
  await page.click('#board .hit.caps');
  check('Tab and the Shifts are greyed in both modes',
    inApl.length > 0 && [...inApl, ...inAbc].every((o) => o < 0.5),
    JSON.stringify({ inApl, inAbc }));
  const attnAt = await page.evaluate(() => {
    const a = document.querySelector('#board .attn').getBoundingClientRect();
    const one = document.querySelector('#board .hit[data-plain="1"]').getBoundingClientRect();
    return { left: a.left < one.left, top: Math.abs(a.top - one.top) < 3, wider: a.width > one.width };
  });
  check('ATTN is top left, and wider than a key', attnAt.left && attnAt.top && attnAt.wider,
    JSON.stringify(attnAt));
  const returnBig = await page.evaluate(() => {
    const r = document.querySelector('#board .controls .return').getBoundingClientRect();
    const e = document.querySelector('#board .controls .erase').getBoundingClientRect();
    return r.width > e.width;
  });
  check('and Return is the biggest control', returnBig, 'it is not');

  // ")LIB 1" by tapping alone, and no physical key touched. ")" is
  // the quote key's glyph face, where a 2741 put it; the letters and
  // the digit come from the plain layer.
  const tapKey = (cap) => page.click(`#board .key[data-plain="${cap}"]`);
  await tapKey("'");                 // ) -- the APL face, the default mode
  await page.click('#board [data-mode=abc]');
  for (const cap of ['L', 'I', 'B']) await tapKey(cap);
  await page.click('#board .key.space');
  await tapKey('1');
  await page.click('#board .controls .key[aria-label^="return"]');
  await page.waitForTimeout(900);
  const shown = await paper(page);
  check('a line entered by tapping alone runs',
    ['EDIT', 'LIFE', 'RACE'].every((n) => shown.includes(n)), JSON.stringify(shown.slice(-200)));

  // The picture's own Return key sends the line, as the button does.
  await page.click('#board [data-mode=idioms]');
  await page.click('#board .list[data-kind=idioms] .entry[title="×/⍳5"]');
  await page.click('#board [data-mode=apl]');
  await page.click('#board .hit.return');
  await page.waitForTimeout(800);
  check("the picture's Return sends the line", (await paper(page)).trim().endsWith('120'),
    JSON.stringify((await paper(page)).slice(-40)));

  // Commands and Idioms insert, and send nothing on their own: a reader
  // always presses Return.
  for (const [modeId, text] of [['commands', ')LIB 1'], ['idioms', '+/⍳10']]) {
    await page.click(`#board [data-mode=${modeId}]`);
    await page.click(`#board .list[data-kind=${modeId}] .entry[title="${text}"]`);
    const line = await page.evaluate(() =>
      document.getElementById('before').textContent + document.getElementById('after').textContent);
    check(`${modeId} inserts ${text} without sending it`, line === text, JSON.stringify(line));
    await page.click('#board .controls .key[aria-label^="return"]');
    await page.waitForTimeout(700);
  }
  await page.click('#board [data-mode=apl]');

  // The overstrikes: a row under the picture in APL mode, holding
  // only what this mode -- (B), which the page opens in -- has, each
  // showing its two parts. A tap inserts the glyph.
  const strikes = () => page.evaluate(() => {
    const row = document.querySelector('#board .strikes');
    return {
      shown: !row.hidden,
      glyphs: [...row.querySelectorAll('.glyph')].map((g) => g.textContent).join(''),
      log: row.querySelector('.strike[aria-label^="log:"] .parts')?.textContent,
    };
  });
  const row = await strikes();
  check('the overstrikes show in APL mode, (B) only', row.shown && row.glyphs.startsWith('⍝')
    && row.glyphs.includes('⍎') && !row.glyphs.includes('⌶') && row.log === '○*', JSON.stringify(row));
  await page.click('#board .strike[aria-label^="log:"]');
  await page.click('#board [data-mode=abc]');
  check('and not in ABC mode', !(await strikes()).shown, 'shown');
  await tapKey('1');
  await page.click('#board .controls .key[aria-label^="return"]');
  await page.waitForTimeout(700);
  check('a tapped overstrike runs', (await paper(page)).trim().endsWith('⍟1\n0'),
    JSON.stringify((await paper(page)).slice(-40)));
  await page.click('#board [data-mode=apl]');

  // The line being typed must never be off screen on a phone.
  const onscreen = await page.evaluate(() => {
    const box = document.getElementById('line').getBoundingClientRect();
    return box.bottom <= innerHeight + 1 && box.top >= 0;
  });
  check('the line being typed is on screen at phone width', onscreen, 'it is not');
  await page.context().close();
}

// 5. Where the board sits and how big it is, kept across a reload.
//    A reader who has made the keys small on a phone must not have
//    to do it again every visit.
{
  const context = await fastContext();
  const page = await context.newPage();
  await page.goto(url, { waitUntil: 'load' });
  await page.waitForTimeout(3000);
  await settle(page);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.click('#show-board');
  await page.click('#board .key.pin');                       // to the top
  await page.click('#board .key.small[aria-label="smaller keys"]');
  const was = await page.evaluate(() => {
    const board = document.getElementById('board');
    return { edge: board.dataset.edge, size: board.dataset.size };
  });
  check('the board moves to the top', was.edge === 'top', was.edge);

  const again = await context.newPage();
  await again.goto(url, { waitUntil: 'load' });
  await again.waitForTimeout(3000);
  await settle(again);
  const now = await again.evaluate(() => {
    const board = document.getElementById('board');
    return {
      edge: board.dataset.edge,
      size: board.dataset.size,
      shown: !board.hidden,
      // Pinned to the top means the board really is above the paper.
      above: board.compareDocumentPosition(document.getElementById('paper'))
        & Node.DOCUMENT_POSITION_FOLLOWING,
    };
  });
  check('and is found where it was left', now.shown && now.edge === was.edge && now.above > 0,
    JSON.stringify(now));
  check('and at the size it was left', now.size === was.size, `${now.size} was ${was.size}`);
  await context.close();
}

// 6. A host that sends the isolation headers itself, which is what
//    `just demo` and `just pages-serve` do. There is nothing for the
//    service worker to forge, so the page must be isolated on the
//    first response and must not need a second load.
{
  const direct = await host(ROOT, true);
  const at = `http://127.0.0.1:${direct.address().port}/demo.html`;
  const page = await (await fastContext()).newPage();
  let loads = 0;
  page.on('load', () => { loads += 1; });
  await page.goto(at, { waitUntil: 'load' });
  await settle(page);
  check('a host that sends the headers needs no service worker',
    await page.evaluate(() => self.crossOriginIsolated), 'not isolated');
  check('and the page loads once', loads === 1, `loaded ${loads} times`);
  check('and the session starts', await typing(page), 'the prompt never came');
  await page.context().close();
  direct.close();
}

// 7. The colophon: below the fold, and not one pixel of the session
//    given up for it. The build facts come from build-info.json, so
//    a page that has them proves the whole path.
{
  const page = await visit();
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(500);
  const fold = await page.evaluate(() => {
    const session = document.getElementById('session');
    const foot = document.querySelector('.colophon');
    return {
      fills: Math.abs(session.getBoundingClientRect().height - innerHeight) <= 1,
      below: foot.getBoundingClientRect().top >= innerHeight - 1,
      scrolls: document.documentElement.scrollHeight > innerHeight,
    };
  });
  check('the session still fills the window exactly', fold.fills, JSON.stringify(fold));
  check('and the colophon is below the fold', fold.below && fold.scrolls, JSON.stringify(fold));

  await page.evaluate(() => document.querySelector('.colophon').scrollIntoView());
  await page.waitForTimeout(300);
  const said = await page.evaluate(() => ({
    built: document.getElementById('built').textContent,
    repo: [...document.querySelectorAll('.colophon a')].map((a) => a.href).join(' '),
  }));
  check('it names the build it is running, as build(host sha time)',
    /^build\(\S+ [0-9a-f]{7,} \d{8}T\d{4}\)$/.test(said.built), said.built);
  check('and the repository and the license',
    said.repo.includes('github.com/sw-vibe-coding/sw-apl'), said.repo);
  // The literate documents: the footer links their index, the index
  // lists BIRDS, and BIRDS is colored by sw-apl-mode's classes.
  const literate = await page.evaluate(async () => {
    const link = document.getElementById('literate');
    const index = await (await fetch(link.href)).text();
    const birds = await fetch(new URL('birds.html', link.href));
    const text = birds.ok ? await birds.text() : '';
    return {
      href: link.getAttribute('href'),
      lists: index.includes('href="birds.html"') && index.includes('href="tttml.html"'),
      colored: text.includes('class="org-sw-apl-primitive"'),
      font: text.includes('../redistributed/apl385-font/APL385.woff2'),
    };
  });
  check('the footer links the literate documents, and they load colored',
    literate.href === 'literate/index.html' && literate.lists && literate.colored && literate.font,
    JSON.stringify(literate));
  check('and it is one wrapping line, not paragraphs',
    (await page.evaluate(() => document.querySelectorAll('.colophon p').length)) === 0
      && (await page.evaluate(() => getComputedStyle(document.querySelector('.colophon')).flexWrap))
        === 'wrap',
    'still prose');

  // The keyboard picture is somebody else's work; the credit is
  // shown exactly when the board is, and points at the license.
  await page.click('#show-board');
  const credit = await page.evaluate(() => {
    const a = document.querySelector('#board .credit a');
    const board = document.getElementById('board');
    return { href: a?.href, visible: !!a && !board.hidden };
  });
  check('the keyboard credit shows with the board',
    credit.visible && credit.href?.includes('images/redistributed/apl-keyboard'),
    JSON.stringify(credit));
  const hidden = await page.evaluate(() => {
    document.getElementById('show-board').click();
    return document.getElementById('board').hidden;
  });
  check('and goes away with it', hidden, 'still shown');

  // The board pins to the top inside the session, not into the
  // colophon: its ground moved when the session became a wrapper.
  await page.click('#show-board');
  await page.click('#board .key.pin');
  const inside = await page.evaluate(() =>
    document.getElementById('board').parentElement.id === 'session');
  check('and the board still pins inside the session', inside, 'it escaped');
  await page.context().close();
}

// 8. What the viewport does to the page. The session must be the
//    height the viewport really is, in portrait and in landscape,
//    and a transcript long enough to overflow must scroll inside
//    the paper without pushing the line or the bar off screen.
{
  const page = await visit();
  for (const [name, size] of [
    ['portrait', { width: 390, height: 844 }],
    ['landscape', { width: 844, height: 390 }],
  ]) {
    await page.setViewportSize(size);
    await page.waitForTimeout(400);
    const fits = await page.evaluate(() => {
      const session = document.getElementById('session');
      const line = document.getElementById('line').getBoundingClientRect();
      return {
        height: Math.round(session.getBoundingClientRect().height),
        want: Math.round(visualViewport?.height ?? innerHeight),
        lineOn: line.bottom <= innerHeight + 1 && line.top >= 0,
      };
    });
    check(`the session is the viewport's height in ${name}`,
      Math.abs(fits.height - fits.want) <= 1, JSON.stringify(fits));
    check(`and the line being typed is on screen in ${name}`, fits.lineOn, JSON.stringify(fits));
  }

  // A transcript that overflows: RACE fills the paper many times over.
  await page.setViewportSize({ width: 390, height: 844 });
  await send(page, ')LOAD 1 RACE');
  await send(page, 'RACE');
  await page.waitForTimeout(2500);
  const long = await page.evaluate(() => {
    const paper = document.getElementById('paper');
    const line = document.getElementById('line').getBoundingClientRect();
    const bar = document.querySelector('.bar').getBoundingClientRect();
    return {
      overflows: paper.scrollHeight > paper.clientHeight + 10,
      scrolled: paper.scrollTop > 0,
      lineOn: line.bottom <= innerHeight + 1,
      barOn: bar.bottom <= innerHeight + 1,
    };
  });
  check('a long transcript scrolls inside the paper',
    long.overflows && long.scrolled, JSON.stringify(long));
  check('and does not push the line or the bar off screen',
    long.lineOn && long.barOn, JSON.stringify(long));
  await page.context().close();
}

// 9. History: what the CLI's line editor does, and what the page
//    could not do until now. Up recalls, down walks back, and down
//    past the end returns the line that was being typed.
{
  const page = await visit();
  const line = () => page.evaluate(() =>
    document.getElementById('before').textContent + document.getElementById('after').textContent);
  const arrow = async (which) => {
    await page.keyboard.press(which);
    await page.waitForTimeout(150);
  };

  await send(page, '2+2');
  await send(page, '3+3');
  await page.waitForTimeout(400);

  await arrow('ArrowUp');
  check('up recalls the last line entered', (await line()) === '3+3', await line());
  await arrow('ArrowUp');
  check('and again the one before it', (await line()) === '2+2', await line());
  await arrow('ArrowUp');
  check('and stops at the oldest', (await line()) === '2+2', await line());
  await arrow('ArrowDown');
  check('down walks back towards the present', (await line()) === '3+3', await line());
  await arrow('ArrowDown');
  check('and past the end is an empty line again', (await line()) === '', await line());

  // A half-typed line is kept, not thrown away by a look at history.
  await page.evaluate(() => {
    const d = new DataTransfer();
    d.setData('text', '9+');
    dispatchEvent(new ClipboardEvent('paste', { clipboardData: d, bubbles: true, cancelable: true }));
  });
  await page.waitForTimeout(150);
  await arrow('ArrowUp');
  check('looking at history does not lose the line being typed',
    (await line()) === '3+3', await line());
  await arrow('ArrowDown');
  check('and coming back gives it back', (await line()) === '9+', await line());

  // A recalled line really runs.
  await arrow('ArrowUp');
  await page.keyboard.press('Enter');
  await page.waitForTimeout(900);
  check('a recalled line runs', (await paper(page)).trim().endsWith('6'),
    JSON.stringify((await paper(page)).slice(-60)));
  await page.context().close();
}

// 9b. An overstrike made on the board strikes, exactly as one made
//     at a physical keyboard does. The board sends its glyphs by
//     paste, and paste used to drop a pending strike and put the glyph
//     beside its base. The owner's own sequence, both ways, compared.
{
  const line = (page) => page.evaluate(() =>
    document.getElementById('before').textContent + document.getElementById('after').textContent);

  const typed = await visit();
  await typed.keyboard.press('a');
  await typed.keyboard.press('Control+BracketRight');
  await typed.keyboard.press('Shift+F');
  const atKeyboard = await line(typed);
  await typed.context().close();

  const tapped = await visit();
  await tapped.click('#show-board');
  await tapped.click('#board [data-mode=abc]');
  await tapped.click('#board .hit[data-plain="A"]');
  await tapped.click('#board .hit[data-plain="BACKSPACE"]');
  await tapped.click('#board [data-mode=apl]');
  await tapped.click('#board .hit[data-plain="F"]');
  const onBoard = await line(tapped);
  await tapped.context().close();

  check('A, overstrike, _ at the keyboard makes one struck glyph',
    atKeyboard === 'A\u0332', JSON.stringify(atKeyboard));
  check('and the same on the board makes the same glyph',
    onBoard === atKeyboard, `board ${JSON.stringify(onBoard)}, keyboard ${JSON.stringify(atKeyboard)}`);
}

// 9c. The underscore key, on the ABC tab: one tap strikes the next
//     letter, two quick taps lock it, a tap while it is on lets go.
//     Only letters are struck, and a struck letter is erased whole.
{
  const line = (page) => page.evaluate(() =>
    document.getElementById('before').textContent + document.getElementById('after').textContent);
  const page = await visit();
  await page.click('#show-board');
  const under = '#board .controls .under';
  const state = () => page.evaluate(() => document.getElementById('board').dataset.under);
  const tapKey = (cap) => page.click(`#board .hit[data-plain="${cap}"]`);
  check('the underscore key is not on the APL tab', !(await page.isVisible(under)), 'shown');
  await page.click('#board [data-mode=abc]');

  await page.click(under);
  check('one tap underscores the next letter only', await state() === 'once', await state());
  for (const cap of ['A', 'B']) await tapKey(cap);
  check('so A then B is A-underscored B', await line(page) === 'A̲B', JSON.stringify(await line(page)));
  await page.click('#board .controls .erase');
  await page.click('#board .controls .erase');
  check('and Erase takes a struck letter whole', await line(page) === '', JSON.stringify(await line(page)));

  await page.click(under);
  await page.click(under);
  check('two quick taps lock it', await state() === 'lock', await state());
  for (const cap of ['A', 'B', '1', 'C']) await tapKey(cap);
  check('locked, every letter is struck and a digit is not',
    await line(page) === 'A̲B̲1C̲', JSON.stringify(await line(page)));
  check('and the lock holds after a digit', await state() === 'lock', await state());
  await page.click(under);
  await tapKey('D');
  check('a tap lets it go', await state() === 'off' && (await line(page)).endsWith('D'),
    JSON.stringify(await line(page)));

  await page.click(under);
  await page.click('#board [data-mode=apl]');
  check('leaving the ABC tab lets it go', await state() === 'off', await state());

  // The struck name runs: X̲←3, then X̲.
  await page.click('#board [data-mode=abc]');
  while (await line(page)) await page.click('#board .controls .erase');
  await page.click(under);
  await tapKey('X');
  await page.click('#board [data-mode=apl]');
  await tapKey('[');                   // ← is the [ key's APL face
  await page.click('#board [data-mode=abc]');
  await tapKey('3');
  await page.click('#board .controls .key[aria-label^="return"]');
  await page.click(under);
  await tapKey('X');
  await page.click('#board .controls .key[aria-label^="return"]');
  await page.waitForTimeout(900);
  check('a name typed with it runs', (await paper(page)).trim().endsWith('X̲\n3'),
    JSON.stringify((await paper(page)).slice(-40)));
  await page.context().close();
}

// 9d. No strike that cannot be finished (the owner's sequence:
//     letters, some underscored, Erase, then the picture's ←, after
//     which every key rang until Erase). And the board says, under
//     the line, what it is in the middle of -- a phone has no hover.
{
  const line = (page) => page.evaluate(() =>
    document.getElementById('before').textContent + document.getElementById('after').textContent);
  const page = await visit();
  await page.click('#show-board');
  await page.click('#board [data-mode=abc]');
  const tapKey = (cap) => page.click(`#board .hit[data-plain="${cap}"]`);
  const at = () => page.evaluate(() => ({
    pending: document.getElementById('line').classList.contains('pending'),
    note: document.getElementById('note').hidden ? '' : document.getElementById('note').textContent,
    lit: document.querySelector('#board .hit[data-plain="BACKSPACE"]').classList.contains('waiting'),
  }));

  await page.click('#board .controls .under');
  check('the underscore key says it is on, under the line',
    (await at()).note.includes('next letter is underscored'), JSON.stringify(await at()));
  await tapKey('X');
  check('and stops saying so when spent', (await at()).note === '', JSON.stringify(await at()));
  await tapKey('BACKSPACE');
  check('← over an underscored letter holds nothing', !(await at()).pending && (await at()).note === '',
    JSON.stringify(await at()));

  await tapKey('A');
  await tapKey('BACKSPACE');
  const waiting = await at();
  check('← over a letter holds it, lit, and says how to go on',
    waiting.pending && waiting.lit && waiting.note.includes('Striking over A'), JSON.stringify(waiting));
  await tapKey('B');
  check('a pair that forms nothing ends the strike, the base kept',
    !(await at()).pending && !(await at()).lit && await line(page) === 'X̲A', JSON.stringify(await line(page)));
  check('and says what A does form', (await at()).note === 'A with B forms no glyph. A forms A̲ with _.',
    JSON.stringify(await at()));
  await tapKey('B');
  check('and typing goes on', await line(page) === 'X̲AB', JSON.stringify(await line(page)));
  check('the hint goes with the next key', (await at()).note === '', JSON.stringify(await at()));

  // The near miss a reader hit: the lamp tried as cap and jot.
  await page.keyboard.press('Shift+C');
  await page.keyboard.press('Control+]');
  await page.keyboard.press('Shift+J');
  check('cap struck with jot points at the lamp, cap with circle',
    (await at()).note === '∩ with ∘ forms no glyph. ∩ forms ⍝ with ○.', JSON.stringify(await at()));
  await page.keyboard.press('Backspace');

  await tapKey('BACKSPACE');
  await tapKey('BACKSPACE');
  check('← again cancels a waiting strike', !(await at()).pending, JSON.stringify(await at()));

  const tips = await page.evaluate(() => ({
    under: document.querySelector('#board .controls .under').title,
    erase: document.querySelector('#board .controls .erase').title,
    back: document.querySelector('#board .hit[data-plain="BACKSPACE"] title')?.textContent,
  }));
  check('the board keys carry tooltips', tips.under && tips.erase && tips.back, JSON.stringify(tips));
  await page.context().close();
}

// 9e. Help closes by its X at the top right and by a click outside it,
//     and opens at the top however far it was scrolled.
{
  const page = await visit();
  const open = () => page.evaluate(() => document.getElementById('help').open);
  await page.click('#show-help');
  const x = await page.evaluate(() => {
    const d = document.getElementById('help').getBoundingClientRect();
    const b = document.querySelector('#help .x button').getBoundingClientRect();
    return { right: d.right - b.right, top: b.top - d.top };
  });
  check('Help has an X at its top right', x.right < 40 && x.top < 40, JSON.stringify(x));
  await page.click('#help .x button');
  check('and the X closes it', !(await open()), 'still open');

  await page.click('#show-help');
  await page.mouse.click(5, 5);
  check('a click outside Help closes it', !(await open()), 'still open');

  await page.click('#show-help');
  await page.evaluate(() => { document.getElementById('help').scrollTop = 400; });
  await page.mouse.click(5, 5);
  await page.click('#show-help');
  const top = await page.evaluate(() => document.getElementById('help').scrollTop);
  check('Help opens scrolled to the top', top === 0, String(top));
  const editor = await page.evaluate(() => [...document.querySelectorAll('#help h3')]
    .some((h) => h.textContent === 'Defining and changing functions' && h.checkVisibility()));
  check('Help has a section on the del editor', editor, 'no section');
  await page.mouse.click(5, 5);
  await page.context().close();
}

// 9g. (C) '80's screen prints a line at a time, as the TRS-80's did:
//     the space bar held freezes it, Shift-@ pauses it until another
//     key, Escape (BREAK) stops it; and BIRDS' DESCRIBE waits after a
//     screenful.
{
  const page = await visitIn('C');
  await send(page, ')LOAD 1 BIRDS');
  const until = async (ok, seconds = 8) => {
    for (let i = 0; i < seconds * 10 && !(await ok()); i++) await page.waitForTimeout(100);
    return ok();
  };
  await enterNow(page, 'DESCRIBE');
  await page.waitForTimeout(200);
  const early = await paper(page);
  check('(C) prints a line at a time', early.includes('BIRDS: THE COMBINATORS THIS APL')
    && !early.includes('STARLING'), early.slice(-200));
  await page.keyboard.down(' ');
  const held = await paper(page);
  await page.waitForTimeout(700);
  check('(C) the space bar held freezes the printing', await paper(page) === held, 'it went on');
  await page.keyboard.up(' ');
  const waits = await until(async () => (await paper(page)).includes('PRESS ENTER TO CONTINUE')
    && await typing(page));
  check('(C) DESCRIBE waits after a screenful', waits, (await paper(page)).slice(-200));
  await send(page, '');
  check('(C) DESCRIBE goes on after Enter', (await paper(page)).includes('NOTHERE SAYS'),
    (await paper(page)).slice(-200));
  await enterNow(page, 'HOWBIRDS');
  await page.waitForTimeout(200);
  await page.keyboard.press('@');
  const paused = await paper(page);
  await page.waitForTimeout(700);
  check('(C) Shift-@ pauses the printing', await paper(page) === paused, 'it went on');
  await page.keyboard.press('x');
  const resumed = await until(async () => (await paper(page)).includes('PRESS ENTER TO CONTINUE')
    && await typing(page));
  check('(C) another key ends the pause', resumed, (await paper(page)).slice(-200));
  await send(page, '');
  await enterNow(page, 'NOTHERE');
  await page.waitForTimeout(200);
  await page.keyboard.press('Escape');
  const back = await until(() => typing(page), 3);
  await page.waitForTimeout(500);
  const after = await paper(page);
  check('(C) BREAK stops the printing', back && !after.includes('FACT 6 IS 720'), after.slice(-200));
  check('(C) BIRDS speaks of THIS APL', !after.includes('APL/360'), 'APL/360 shows');
  await page.context().close();
}

// 9e'. Help in (C) '80 is (C)'s alone: the TRS-80's keyboard and )DEF,
//      not the 2741's picture or the del.
{
  const page = await visitIn('C');
  await page.click('#show-help');
  const help = await page.evaluate(() => {
    const shown = (el) => el.checkVisibility();
    const text = [...document.querySelectorAll('#help *')]
      .filter((el) => el.children.length === 0 && shown(el))
      .map((el) => el.textContent).join(' ');
    const keyboard = [...document.querySelectorAll('#help img')].some(shown);
    return { text, keyboard };
  });
  check('Help in (C) has no 2741 keyboard', !help.keyboard, 'the picture shows');
  check('Help in (C) shows )DEF', help.text.includes(')DEF'), 'no )DEF');
  check('Help in (C) shows no del', !help.text.includes('∇'), 'a del shows');
  check('Help in (C) names no other mode', !/'70|'75/.test(help.text), 'another mode');
  await page.mouse.click(5, 5);
  await page.context().close();
}

// (B) '75 and (C) '80 open in 3D: the owner's model of the machine,
// with Closeup, Half and Full over it, its screen the session's, drawn
// again when a line is entered; 2D brings back the picture, its glass
// holding the screen.
async function machine3d(page, mode, name) {
  await page.waitForFunction(() => document.getElementById('model')?.screen
    || /could not/.test(document.getElementById('model')?.textContent ?? ''), null, { timeout: 30000 })
    .catch(() => {});
  const glass = () => page.evaluate(() => {
    const c = document.getElementById('model').screen;
    if (!c) return null;
    const px = c.getContext('2d').getImageData(0, 0, c.width, c.height).data;
    let lit = 0;
    let sum = 0;
    for (let k = 0; k < px.length; k += 4) {
      if (px[k + 1] > 120) { lit++; sum = (sum * 31 + k) % 1000000007; }
    }
    return { lit, sum, views: [...document.querySelectorAll('#model .zoom button')].map((b) => b.textContent),
      three: document.body.classList.contains('model3d') };
  });
  const first = await glass();
  await page.keyboard.type('2-3');
  await page.keyboard.press('Enter');
  await page.waitForTimeout(800);
  const then = await glass();
  check(`(${mode}) opens in 3D, the ${name} with Closeup, Half and Full, its screen drawn again after a line`,
    first !== null && first.three && ['Closeup', 'Half', 'Full', '+', '−'].every((v) => first.views.includes(v))
      && then.lit > first.lit && then.sum !== first.sum, JSON.stringify({ first, then }));
  await page.click('nav.bar >> text=/^2D$/');
  await page.waitForTimeout(300);
  check(`(${mode}) 2D brings back the picture`, await page.evaluate(() => document.getElementById('model').hidden
    && !document.body.classList.contains('model3d')), 'still in 3D');
}

// 9e''. (B) '75's 5100: the page opens with the session in the CRT,
//       zoomed so the glass and a little bezel fill the room; a line
//       typed there is answered there; Whole machine shows it all, and
//       the switch puts the session back on paper. (A) and (C) have no
//       switch; (C)'s screen is in its monitor.
{
  const page = await visitIn('B');
  await machine3d(page, 'B', '5100');
  const seen = () => page.evaluate(() => {
    const glass = document.querySelector('#crt .glass');
    const room = document.getElementById('crt').getBoundingClientRect();
    const box = glass.getBoundingClientRect();
    return { inside: glass.contains(document.getElementById('paper')),
      fill: Math.max(box.width / room.width, box.height / room.height) };
  });
  const first = await seen();
  check('(B) opens with the session in the CRT', first.inside, 'paper not in the glass');
  check('(B) opens zoomed to the CRT', first.fill > 0.75, `fills ${first.fill}`);
  // The 2741's keys, which the page's keyboard is: - types + and +
  // types ÷ (keymap.json), so 2-3 on the keys is 2+3 on the paper.
  await page.keyboard.type('2-3');
  await page.keyboard.press('Enter');
  await page.waitForFunction(() => /\n5\n/.test(document.getElementById('paper').textContent));
  await page.click('#crt .zoom');
  const whole = await seen();
  check('(B) Whole machine shows the render', whole.fill < 0.5, `fills ${whole.fill}`);
  await page.click('#show-crt');
  const back = await page.evaluate(() => !document.getElementById('crt').contains(document.getElementById('paper')));
  check('(B) the switch puts the session on paper', back, 'still in the glass');
  await page.click('#show-crt');
  await page.context().close();
  for (const mode of ['A', 'C']) {
    const other = await visitIn(mode);
    check(`(${mode}) has no 5100 switch`, !(await other.$('#show-crt')), 'a switch');
    if (mode === 'C') await machine3d(other, 'C', 'TRS-80');
    if (mode === 'C') {
      const seen = await other.evaluate(() => {
        const glass = document.querySelector('.monitor .glass');
        return { inside: glass.contains(document.getElementById('paper')),
          wide: glass.getBoundingClientRect().width / innerWidth };
      });
      check('(C) screen is in the monitor\'s glass', seen.inside, 'paper outside it');
      check('(C) monitor fills its room', seen.wide > 0.35, `${seen.wide} of the window`);
    }
    await other.context().close();
  }
}

// 9e'''. (D) '83's desk: the session on the green monochrome glass, a
//        320 by 200 canvas on the color one, the view following Mono,
//        Color and Alt-F4; the timeline's D'83 callout leads here. It
//        opens in 3D, the PC's monitors showing both.
{
  const page = await visitIn('D');
  await machine3d(page, 'D', 'PC');
  const seen = await page.evaluate(() => ({
    inside: document.querySelector('#desk .mono').contains(document.getElementById('paper')),
    canvas: [document.querySelector('#desk canvas.color')?.width, document.querySelector('#desk canvas.color')?.height],
    view: document.getElementById('desk').dataset.view,
  }));
  check('(D) puts the session on the green screen', seen.inside, 'paper not in the glass');
  check('(D) has a 320 by 200 color frame', seen.canvas.join() === '320,200', `${seen.canvas}`);
  check('(D) opens on the monochrome screen', seen.view === 'mono', seen.view);
  await page.keyboard.press('Alt+F4');
  const view = await page.evaluate(() => document.getElementById('desk').dataset.view);
  check('(D) Alt-F4 zooms to the color screen', view === 'color', view);
  // Back in 3D, a picture AP205 draws is on the color monitor.
  await page.click('#view3d');
  await send(page, ')LOAD 1 GRAPHICS');
  await send(page, 'WAVE');
  const painted = await page.waitForFunction(() => Number(document.getElementById('model').dataset.painted) > 0,
    null, { timeout: 20000 }).then(() => true, () => false);
  check('(D) in 3D, a picture is drawn on the color monitor', painted,
    await page.evaluate(() => JSON.stringify(document.getElementById('model').dataset)));
  await page.context().close();
}

// 9f. Line editing, [N⎕M], in (A): the marks line keeps its leading
//     blanks, since a mark's position is the whole point of it.
{
  const page = await visitIn('A');
  for (const line of ['∇F', 'X←1', '[1⎕6]', ' 2', '+', '∇']) await send(page, line);
  await send(page, '∇F[⎕]∇');
  const said = await paper(page);
  check('[1⎕6] with a mark under ← opens two blanks before it',
    said.includes('[1]   X  ←1\n'), JSON.stringify(said.slice(-160)));
  check('and the fill lands in them', said.trimEnd().endsWith('[1]   X+ ←1\n      ∇'),
    JSON.stringify(said.slice(-80)));
  await page.context().close();
}

// 9g. In (B), [n⎕] puts the statement in the line to be typed over
//     in place, as the 5110 does; Return enters it as it then stands.
{
  const page = await visit();
  for (const line of ['∇F', 'X←1', '[1⎕]']) await send(page, line);
  const typed = await page.evaluate(() =>
    document.getElementById('before').textContent + document.getElementById('after').textContent);
  check('(B) [1⎕] offers line 1 to type over', typed === '[1]   X←1', JSON.stringify(typed));
  await page.keyboard.press('Backspace');
  await page.keyboard.press('2');
  await page.keyboard.press('Enter');
  await page.waitForTimeout(900);
  await send(page, '∇');
  await send(page, '∇F[⎕]∇');
  check('and Return enters it as edited', (await paper(page)).includes('[1]   X←2\n      ∇'),
    JSON.stringify((await paper(page)).slice(-120)));
  await page.context().close();
}

// 10. ATTN in the browser. A loop that runs forever must stop, by
//     Escape, by Ctrl-[, and by the board's key -- the last being the
//     only way on a touch screen, which has no Escape at all. Each
//     starts a real `→1` loop and waits for INTERRUPT with a deadline,
//     because a loop that cannot be stopped would otherwise hang the
//     check.
{
  const LOOP = ['∇SPIN', 'X←1', '→1', '∇'];
  const stopped = (page) => page.evaluate(() =>
    document.getElementById('paper').textContent.includes('INTERRUPT'));
  const until = async (page, test, ms) => {
    for (let waited = 0; waited < ms; waited += 100) {
      if (await test(page)) return true;
      await page.waitForTimeout(100);
    }
    return false;
  };
  const busy = (page) => page.evaluate(() =>
    document.getElementById('line').classList.contains('waiting'));

  for (const [how, press] of [
    ['Escape', (page) => page.keyboard.press('Escape')],
    ['Ctrl-[', (page) => page.keyboard.press('Control+BracketLeft')],
    ['the board key', (page) => page.click('#board .key.attn')],
  ]) {
    const page = await visit();
    await page.setViewportSize({ width: 390, height: 844 });
    if (how === 'the board key') await page.click('#show-board');
    for (const line of LOOP) await send(page, line);
    await page.evaluate(() => {
      const d = new DataTransfer();
      d.setData('text', 'SPIN');
      dispatchEvent(new ClipboardEvent('paste', { clipboardData: d, bubbles: true, cancelable: true }));
      dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
    });
    const running = await until(page, busy, 2000);
    await page.waitForTimeout(300);
    await press(page);
    const ok = running && await until(page, stopped, 8000);
    check(`${how} stops a loop that runs forever`, ok,
      JSON.stringify((await paper(page)).slice(-80)));
    await page.context().close();
  }

  // An ATTN at the prompt has nothing to stop, and must not linger and
  // stop the next statement the instant it starts.
  {
    const page = await visit();
    await page.keyboard.press('Escape');
    await send(page, '2+2');
    const said = await paper(page);
    check('an ATTN at the prompt does not stop the next line',
      !said.includes('INTERRUPT') && said.trim().endsWith('4'), JSON.stringify(said.slice(-40)));
    await page.context().close();
  }
}

// 11. The header: the name, which leads back to the timeline, and the
//     current mode's name alone -- (B) on a first visit -- described to
//     mouse, touch and screen reader alike (owner, 2026-11-11).
{
  const page = await visit();
  // (B) opens zoomed onto the 5100, where the header gives way to the
  // CRT (b75-crt-default); Whole machine brings it back.
  if (await page.evaluate(() => document.body.classList.contains('crt-zoomed'))) {
    await page.click('#crt .zoom');
  }
  const header = () => page.evaluate(() => ({
    name: document.querySelector('header .name')?.textContent,
    home: document.querySelector('header .name')?.getAttribute('href'),
    modes: [...document.querySelectorAll('header .mode-name [data-mode]')]
      .filter((m) => !m.hidden)
      .map((m) => ({ shows: m.textContent.trim(), title: m.title, spoken: m.getAttribute('aria-label') })),
    tabs: document.querySelectorAll('header [role=tab]').length,
    about: document.getElementById('mode-about').textContent,
    aboutHidden: document.getElementById('mode-about').hidden,
  }));
  const head = await header();
  const [b] = head.modes;
  check('the header is sw-apl, back to the timeline, and the mode',
    head.name === 'sw-apl' && head.home === './' && b?.shows === "B '75", JSON.stringify(head));
  check('one mode, the current one, and no tabs',
    head.modes.length === 1 && head.tabs === 0, JSON.stringify(head));
  check("(B)'s tooltip says IBM 5100-inspired", b.title === 'IBM 5100-inspired', b.title);
  check('and a screen reader hears the words, not the letter alone',
    b.spoken === '1975, IBM 5100-inspired', b.spoken);
  await page.click('#mode-b');
  check('a tap on the mode shows its words where there is no hover',
    head.aboutHidden && !(await page.evaluate(() => document.getElementById('mode-about').hidden))
      && head.about === 'IBM 5100-inspired',
    'the description did not appear');

  // The session is (B): execute and the system variables, no )ORIGIN.
  await send(page, "\u234e'2+3'");
  check('(B) executes', (await paper(page)).trim().endsWith('5'),
    JSON.stringify((await paper(page)).slice(-60)));
  await send(page, '\u2395IO');
  check('(B) has the quad system variables', (await paper(page)).trim().endsWith('1'),
    JSON.stringify((await paper(page)).slice(-60)));
  // ⎕AV's placeholders -- U+E000 plus the position, where the 5110 had
  // a character sw-apl cannot hold as one -- are drawn as dim dots.
  await send(page, '\u2395AV');
  const shown = await page.evaluate(() => {
    const paperEl = document.getElementById('paper');
    return {
      pua: /[\uE000-\uF8FF]/.test(paperEl.textContent),
      dots: paperEl.querySelectorAll('.pua').length,
      title: paperEl.querySelector('.pua')?.title,
    };
  });
  check("(B)'s \u2395AV shows no Private Use Area character on the paper",
    !shown.pua && shown.dots > 0 && /^U\+E0[0-9A-F]{2}$/.test(shown.title ?? ''), JSON.stringify(shown));
  // The glyphs are drawn in the page's own APL385 Unicode: the face
  // is declared, the file is served with its terms beside it, and the
  // browser can draw an APL glyph in it.
  const font = await page.evaluate(async () => {
    await document.fonts.load('15px "APL385 Unicode"', '\u2374');
    const base = 'redistributed/apl385-font/';
    const size = async (f) => {
      const r = await fetch(new URL(base + f, location.href));
      return r.ok ? (await r.blob()).size : 0;
    };
    return {
      declared: [...document.fonts].some((f) => f.family.replace(/"/g, '') === 'APL385 Unicode'),
      drawn: document.fonts.check('15px "APL385 Unicode"', '\u2374\u2395\u234e'),
      woff2: await size('APL385.woff2'),
      terms: (await size('LICENSE')) > 0 && (await size('ATTRIBUTION.md')) > 0,
    };
  });
  check('the page draws its glyphs in its own APL385 Unicode, with its terms',
    font.declared && font.drawn && font.woff2 > 50000 && font.terms, JSON.stringify(font));
  await send(page, '8 2\u23553.14159');
  check('(B) formats', (await paper(page)).trimEnd().endsWith('    3.14'),
    JSON.stringify((await paper(page)).slice(-60)));
  await send(page, ')ORIGIN 0');
  check("(B) has no )ORIGIN", /INCORRECT COMMAND/.test((await paper(page)).slice(-60)),
    JSON.stringify((await paper(page)).slice(-60)));

  // The board is built for (B): execute struck from up tack jot's pair.
  const line = () => page.evaluate(() =>
    document.getElementById('before').textContent + document.getElementById('after').textContent);
  await page.evaluate(() => {
    const d = new DataTransfer();
    d.setData('text', '\u22a5');
    dispatchEvent(new ClipboardEvent('paste', { clipboardData: d, bubbles: true, cancelable: true }));
  });
  await page.keyboard.press('Control+BracketRight');
  await page.keyboard.press('Shift+J');
  check("the board composes (B)'s overstrikes", (await line()) === '\u234e', await line());
  await page.keyboard.press('Backspace');

  // Another mode is another visit, by the address the timeline links
  // to: a new session, in (A).
  await page.goto(`${url}?mode=A`, { waitUntil: 'load' });
  await page.waitForTimeout(1500);
  await settle(page);
  const now = await header();
  check('the address starts the session in (A)',
    now.modes.length === 1 && now.modes[0].shows === "A '70"
      && now.about === 'APL\\360-inspired' && new URL(page.url()).searchParams.get('mode') === 'A',
    JSON.stringify(now));
  await send(page, 'X');
  check('in a clear workspace', /VALUE ERROR/.test(await paper(page)),
    JSON.stringify((await paper(page)).slice(-60)));
  await send(page, "\u234e'2+3'");
  // The error names the glyph, so its first line can be long, and the
  // caret lines and the prompt follow it.
  check('(A) has no execute', /CHARACTER ERROR/.test((await paper(page)).slice(-160)),
    JSON.stringify((await paper(page)).slice(-60)));
  await send(page, ')ORIGIN 0');
  check('(A) has )ORIGIN', (await paper(page)).trim().endsWith('WAS 1'),
    JSON.stringify((await paper(page)).slice(-60)));

  // The mode is remembered: the next visit, at the bare address, is (A).
  await page.goto(url, { waitUntil: 'load' });
  await page.waitForTimeout(1500);
  await settle(page);
  check('the next visit comes back in (A)', (await header()).modes[0]?.shows === "A '70",
    JSON.stringify(await header()));
  await page.context().close();
}

// 11b. The board per mode. Every APL symbol sits on the same key on a
//     2741 and on the 5100 family, so both modes share the picture;
//     (B) adds a CMD mode, the 5110's key-front legends, and each
//     mode's Commands list holds only commands it has.
{
  const board = async (page) => {
    await page.click('#show-board');
    return page.evaluate(() => ({
      tabs: [...document.querySelectorAll('#board .modes [role=tab]')].map((t) => t.dataset.mode),
      commands: [...document.querySelectorAll('#board .list[data-kind=commands] .entry')].map((e) => e.title),
      cmd: [...document.querySelectorAll('#board .list[data-kind=cmd] .entry')].map((e) => e.title),
    }));
  };
  const b = await visit();
  const inB = await board(b);
  check("(B)'s board has a CMD mode, the 5110's key-front legends",
    inB.tabs.includes('cmd') && inB.cmd.includes('⎕NC') && inB.cmd.includes('⍎'), JSON.stringify(inB));
  check("and its commands are (B)'s: )LIBS, and no )ORIGIN",
    inB.commands.includes(')LIBS') && !inB.commands.some((c) => c.startsWith(')ORIGIN')),
    JSON.stringify(inB.commands));
  await b.click('#board [data-mode=cmd]');
  await b.click('#board .list[data-kind=cmd] .entry[title="⍎"]');
  const typed = await b.evaluate(() =>
    document.getElementById('before').textContent + document.getElementById('after').textContent);
  check('a CMD key types its legend', typed === '⍎', JSON.stringify(typed));
  await b.context().close();
  const a = await visitIn('A');
  const inA = await board(a);
  check("(A)'s board has no CMD mode, and has )ORIGIN",
    !inA.tabs.includes('cmd') && inA.commands.some((c) => c.startsWith(')ORIGIN'))
      && inA.commands.includes(')LIBS'), JSON.stringify(inA));
  await a.context().close();
}

// 11c. A library from another repository, fetched by URL: library 2,
//     EXTENDED, from a second server standing in for the owner's
//     workspaces repository on GitHub. It is listed, loaded and run,
//     by mode; one that will not load is said so, and the session
//     starts without it.
{
  const other = await host('tests/libs/extended');
  const index = `http://127.0.0.1:${other.address().port}/library.json`;
  serving.set('/libraries.json', JSON.stringify([
    { number: 2, name: 'EXTENDED', index },
    { number: 3, name: 'NOPE', index: `http://127.0.0.1:${other.address().port}/missing.json` },
  ]));
  const b = await visit();
  await send(b, ')LIBS');
  const said = await paper(b);
  check('a library that will not load is said so', said.includes('LIBRARY 3 (NOPE) COULD NOT BE LOADED.'),
    JSON.stringify(said.slice(0, 200)));
  check(')LIBS lists 0, 1 and the library fetched as 2',
    said.trimEnd().endsWith('0 USER\n1 CORE\n2 EXTENDED'), JSON.stringify(said.slice(-60)));
  await send(b, ')LIB 2');
  check("(B)'s )LIB 2 lists what runs in (B)", (await paper(b)).trimEnd().endsWith('GREET\nNEWER'),
    JSON.stringify((await paper(b)).slice(-40)));
  await send(b, ')LOAD 2 GREET');
  await send(b, 'HELLO');
  check(')LOAD 2 loads it, and it runs', (await paper(b)).trimEnd().endsWith('HELLO FROM LIBRARY 2'),
    JSON.stringify((await paper(b)).slice(-60)));
  await b.context().close();
  const a = await visitIn('A');
  await send(a, ')LIB 2');
  check("(A)'s )LIB 2 lists only what runs in (A)", (await paper(a)).trimEnd().endsWith('GREET'),
    JSON.stringify((await paper(a)).slice(-40)));
  await a.context().close();
  other.close();
  serving.set('/libraries.json', '[]');
}

// 12. Installable: the manifest a browser reads before it offers to
//    install, and the icons it shows afterwards. Relative start_url
//    and scope, so it installs from a project page's sub-path too.
{
  const page = await visit();
  const missed = [];
  page.on('response', (r) => { if (r.status() >= 400) missed.push(r.url()); });
  const manifest = await page.evaluate(async () => {
    const link = document.querySelector('link[rel=manifest]');
    if (!link) return null;
    return fetch(link.href).then((r) => (r.ok ? r.json() : null));
  });
  check('there is a manifest', manifest !== null, 'none');
  check('it names the app and installs standalone',
    manifest?.short_name === 'sw-apl' && manifest?.display === 'standalone',
    JSON.stringify(manifest && { n: manifest.short_name, d: manifest.display }));
  check('its start_url and scope are relative',
    !String(manifest?.start_url).startsWith('/') && !String(manifest?.scope).startsWith('/'),
    `${manifest?.start_url} ${manifest?.scope}`);
  check('it offers the sizes an install needs, one of them maskable',
    ['192x192', '512x512'].every((s) => manifest?.icons?.some((i) => i.sizes === s))
      && manifest?.icons?.some((i) => i.purpose === 'maskable'),
    JSON.stringify(manifest?.icons?.map((i) => `${i.sizes} ${i.purpose}`)));

  // Every icon, the favicon and the apple-touch icon must actually
  // be there: a manifest naming a missing icon installs a blank tile.
  const icons = [
    ...(manifest?.icons ?? []).map((i) => i.src),
    'favicon.ico',
    'apple-touch-icon.png',
  ];
  const got = await page.evaluate(async (list) => {
    const out = {};
    for (const src of list) {
      const r = await fetch(new URL(src, location.href));
      out[src] = r.ok ? (await r.blob()).size : 0;
    }
    return out;
  }, icons);
  check('and every icon it names is really there',
    Object.values(got).every((size) => size > 500), JSON.stringify(got));
  check('and nothing 404s on the way', missed.length === 0, missed.join(' '));
  await page.context().close();
}

// 13. Espanso, and any other OS-level expander. It watches the
//    keystrokes before the browser sees them, so the 2741 map
//    cannot hide a trigger from it -- but it replaces what was
//    typed either by sending backspaces and the glyph as a key, or
//    by pasting, and the page has to accept both. Backtick is not
//    in the keymap, so the trigger passes through untouched.
{
  const page = await visit();
  const line = () => page.evaluate(() =>
    document.getElementById('before').textContent + document.getElementById('after').textContent);

  await page.keyboard.press('`');
  await page.keyboard.press('r');
  check('an expander trigger reaches the line untouched', (await line()) === '`R', await line());

  await page.keyboard.press('Backspace');
  await page.keyboard.press('Backspace');
  await page.evaluate(() => dispatchEvent(new KeyboardEvent('keydown', { key: '⍴', bubbles: true })));
  check('a glyph sent as a keystroke arrives as itself', (await line()) === '⍴', await line());

  await page.evaluate(() => {
    const d = new DataTransfer();
    d.setData('text', '⍳5');
    dispatchEvent(new ClipboardEvent('paste', { clipboardData: d, bubbles: true, cancelable: true }));
  });
  check('and a glyph pasted in arrives as itself', (await line()) === '⍴⍳5', await line());
  await page.context().close();
}

// 14. Under a sub-path, which is where GitHub Pages actually serves
//    a project page from. Nothing must be fetched from the root.
{
  const sub = await host(ROOT, false, PREFIX);
  const at = `http://127.0.0.1:${sub.address().port}${PREFIX}demo.html`;
  const page = await (await fastContext()).newPage();
  const missed = [];
  page.on('response', (r) => { if (r.status() >= 400) missed.push(r.url()); });
  await page.goto(at, { waitUntil: 'load' });
  await page.waitForTimeout(3500);
  await settle(page);
  check('the page works under a sub-path', await typing(page),
    JSON.stringify((await paper(page)).slice(-200)));
  check('and fetches nothing from the root',
    missed.filter((u) => !u.endsWith('favicon.ico')).length === 0, missed.join(' '));
  await send(page, ')LIB 1');
  const shown = await paper(page);
  check('and runs a line there',
    ['EDIT', 'LIFE', 'RACE'].every((n) => shown.includes(n)), JSON.stringify(shown.slice(-160)));
  await page.context().close();
  sub.close();
}

// 15. A browser that refuses the isolation worker. Registration that
//    fails with "the operation was aborted" is cleaned up and tried
//    again; one that fails every time says why, and Help still opens.
{
  const refusing = (times) => `(() => {
    const real = navigator.serviceWorker.register.bind(navigator.serviceWorker);
    let left = ${times};
    navigator.serviceWorker.register = (...args) => left-- > 0
      ? Promise.reject(new DOMException('The operation was aborted.', 'AbortError'))
      : real(...args);
  })()`;
  const context = await fastContext();
  await context.addInitScript(refusing(1));
  const once = await context.newPage();
  await once.goto(url, { waitUntil: 'load' });
  await once.waitForTimeout(4000);
  await settle(once);
  check('a registration aborted once is tried again, and the session starts',
    await typing(once), JSON.stringify((await paper(once)).slice(-200)));
  await context.close();

  const stuck = await fastContext();
  await stuck.addInitScript(refusing(99));
  const never = await stuck.newPage();
  await never.goto(url, { waitUntil: 'load' });
  await never.waitForTimeout(5000);
  await settle(never);
  const said = await paper(never);
  check('one aborted every time says why', /NO SHARED MEMORY.*AbortError/.test(said),
    JSON.stringify(said.slice(-200)));
  await never.click('#show-help');
  check('and Help still opens',
    await never.evaluate(() => document.getElementById('help').open), 'Help did not open');
  const told = await never.evaluate(() => document.getElementById('diagnosis').textContent);
  check('with what the browser said, to send', /"isolated": false/.test(told), JSON.stringify(told));
  await stuck.close();

  // A tab whose count of reloads is already used up -- by earlier
  // attempts, or a build before this one -- still tries again when
  // it is reloaded: giving up starts the count afresh.
  const spent = await fastContext();
  await spent.addInitScript(() => sessionStorage.setItem('apl-isolation-reloads', '9'));
  const again = await spent.newPage();
  await again.goto(url, { waitUntil: 'load' });
  await again.waitForTimeout(1500);
  const count = await again.evaluate(() => sessionStorage.getItem('apl-isolation-reloads'));
  check('a spent count of reloads is started again', count === null || Number(count) < 9, count);
  await spent.close();
}

// 16. With the network off. Once loaded, the page runs offline: the
//     worker kept a copy of what it fetched. And a rebuild underneath
//     is still what a reload online gets -- the copy is only ever the
//     fallback -- after which offline is the new build too.
// Around the timeline: the coming-soon page leads back to the root,
// an old address naming a mode at the root reaches the demo, and the
// demo's title leads home.
{
  const context = await fastContext();
  const page = await context.newPage();
  const at = () => page.url().replace(home, '');
  await page.goto(`${home}coming-soon.html`, { waitUntil: 'load' });
  check('the placeholder says Coming soon...',
    await page.textContent('h1') === 'Coming soon...', await page.textContent('h1'));
  await page.click('a');
  await page.waitForURL(home);
  check('and links back to the root', at() === '', at());
  await page.goto(`${home}?mode=A`, { waitUntil: 'load' });
  await page.waitForURL(`${home}demo.html?mode=A`);
  check('an old address with a mode forwards to the demo', at() === 'demo.html?mode=A', at());
  for (const mode of ['A', 'B', 'C']) {
    const demo = await visitIn(mode);
    check(`the demo's sw-apl in (${mode}) links home`,
      await demo.evaluate(() => document.querySelector('header a.name').href) === home,
      await demo.textContent('header .name'));
    await demo.close();
  }
  await context.close();
}

// The site's root: the timeline of APL, opening at 1970 with the A'70
// demo whole in view, its demos linked, its future
// demos marked, and the strip within the window.
{
  const context = await fastContext({ viewport: { width: 1440, height: 800 } });
  const page = await context.newPage();
  const missed = [];
  page.on('response', (r) => { if (r.status() >= 400) missed.push(r.url()); });
  await page.goto(home, { waitUntil: 'load' });
  await page.waitForTimeout(1500);
  const seen = await page.evaluate(() => {
    const boxes = [...document.querySelectorAll('.track .callout')];
    const demo = (name) => boxes.find((b) => b.querySelector('.demo')?.textContent.startsWith(name));
    const a70 = demo("A'70")?.getBoundingClientRect();
    return {
      callouts: boxes.length,
      links: ["A'70", "U'74", "B'75", "C'80", "D'83", "E'95"].map((n) => demo(n)?.querySelector('a')?.getAttribute('href')),
      future: boxes.filter((b) => b.querySelector('.shot')?.dataset.tip === 'Future demo').length,
      a70: Boolean(a70) && a70.left >= 0 && a70.right <= innerWidth,
      broken: [...document.images].filter((i) => !i.naturalWidth).length,
      legend: document.querySelector('.legend')?.textContent.includes('1995 APL2'),
      zoom: parseFloat(document.querySelector('.track').style.zoom || '1'),
      axis: document.querySelector('.line').getBoundingClientRect().top < innerHeight,
      built: document.getElementById('built')?.textContent,
      license: document.querySelector('footer a[href$="LICENSE"]')?.textContent,
    };
  });
  check('the root is the timeline, every callout drawn and every picture loaded',
    seen.callouts > 30 && seen.broken === 0, JSON.stringify(seen));
  check("it opens with the A'70 demo whole in view", seen.a70, JSON.stringify(seen));
  check('its six live demos link to the demo, a mode each',
    seen.links.join() === 'demo.html?mode=A,demo.html?mode=U,demo.html?mode=B,demo.html?mode=C,demo.html?mode=D,demo.html?mode=E',
    JSON.stringify(seen.links));
  // APL\1130; the others' demos are live.
  check('one picture says Future demo', seen.future === 1, JSON.stringify(seen));
  check('the legend has the owner\'s years', seen.legend, JSON.stringify(seen));
  // Text size comes first (owner, 2026-11-10): the strip is drawn smaller
  // to fit no further than 90 per cent, and the page scrolls past that;
  // the axis is always in view when it opens.
  check('the text is never shrunk below 90 per cent, and the axis is in view',
    seen.zoom >= 0.9 && seen.axis, JSON.stringify(seen));
  const info = JSON.parse(await readFile(join(ROOT, 'build-info.json'), 'utf8'));
  check('the footer says the license and the build',
    seen.license === 'MIT License'
      && seen.built === `build(${info.host} ${info.commit.split(' ')[0]} ${info.built_at.replace(/[-:]/g, '').slice(0, 13)})`,
    JSON.stringify({ license: seen.license, built: seen.built }));
  check('nothing on the timeline is missing', missed.length === 0, missed.join());
  await context.close();
}

// (U) '74, a batch job and not a session: the timeline's link reaches
// deck.html, which shows a deck a card at a time, in 2D and in the
// 029 in 3D, and submits it for a printout on green-bar paper.
{
  const context = await fastContext({ viewport: { width: 1280, height: 900 } });
  const page = await context.newPage();
  const missed = [];
  page.on('response', (r) => { if (r.status() >= 400) missed.push(r.url()); });
  await page.goto(`${url}?mode=U`, { waitUntil: 'load' });
  await page.waitForFunction(() => document.getElementById('where')?.textContent, null, { timeout: 20000 })
    .catch(() => {});
  const card = await page.evaluate(() => ({
    at: location.pathname.split('/').pop(),
    where: document.getElementById('where').textContent,
    decks: document.getElementById('deck').options.length,
    cards: document.getElementById('cards').children.length,
    drawn: document.getElementById('card').height > 0,
  }));
  check('the deck page opens in 3D, the 029 drawn',
    await page.waitForFunction(() => document.body.classList.contains('model3d')
      && document.querySelector('#model canvas'), null, { timeout: 30000 }).then(() => true, () => false),
    'not in 3D');
  await page.click('#view');
  check('mode U is the deck page, its first deck on its first card',
    card.at === 'deck.html' && card.where === `Card 1 of ${card.cards}` && card.decks >= 9 && card.drawn,
    JSON.stringify(card));
  await page.click('#next');
  check('the next card is shown', await page.textContent('#where') === `Card 2 of ${card.cards}`,
    await page.textContent('#where'));
  const line = await page.evaluate(() => {
    const el = document.getElementById('line');
    return { text: el.textContent.trimEnd(), size: parseFloat(getComputedStyle(el).fontSize),
      card: document.querySelector('#cards li[aria-current]').textContent.trimEnd(),
      at: el.querySelector('.at')?.textContent };
  });
  check('the card is printed above it, large: 18 points or more, the punch marked',
    line.text === line.card && line.size >= 24 && line.at?.length === 1, JSON.stringify(line));
  // Stepping through the deck keeps the page where it is, so the
  // arrows stay under the pointer; only the list scrolls.
  await page.setViewportSize({ width: 1280, height: 600 });
  await page.evaluate(() => window.scrollTo(0, 0));
  const steps = Math.min(8, card.cards - 2);
  for (let i = 0; i < steps; i++) await page.click('#next');
  await page.click('#prev');
  await page.click('#prev');
  const still = await page.evaluate(() => [window.scrollY, document.getElementById('where').textContent]);
  check('the arrows step through the deck without scrolling the page',
    still[0] === 0 && still[1] === `Card ${steps} of ${card.cards}`, JSON.stringify(still));
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.click('#view');
  const three = await page.waitForFunction(() => document.querySelector('#model canvas'), null, { timeout: 30000 })
    .then(() => true, () => false);
  check('the 3D view draws the 029', three, 'no canvas in #model');
  await page.click('#view');
  await page.click('#submit');
  const later = await page.evaluate(() => !document.getElementById('later').hidden
    && document.getElementById('later').textContent.includes('A FEW MOMENTS LATER'));
  check('Submit shows the title card while the job runs', later, 'no title card');
  await page.waitForFunction(() => document.getElementById('later').hidden
    && !document.getElementById('printout').hidden, null, { timeout: 10000 })
    .catch(() => {});
  const printout = await page.evaluate(() => ({
    shown: !document.getElementById('printout').hidden,
    lines: document.getElementById('paper').innerText.split('\n').map((l) => l.trimEnd()),
  }));
  check('Submit returns the printout: the banner, the answer, the end of the run',
    printout.shown && printout.lines.includes('UNIVERSITY OF MARYLAND APL')
      && printout.lines.includes('1 3') && printout.lines.includes('END OF RUN'),
    JSON.stringify(printout.lines.slice(0, 6)));
  // The keypunch: repunch a card from the printout and resubmit.
  await page.selectOption('#deck', { label: 'Typos' });
  await page.evaluate(() => localStorage.clear());
  await page.click('#restore');
  await page.click('#submit');
  await page.waitForFunction(() => document.getElementById('later').hidden
    && !document.getElementById('printout').hidden, null, { timeout: 10000 })
    .catch(() => {});
  await page.click('#paper .spot >> text=CARD 4 COLUMN 11');
  const at = await page.evaluate(() => [document.getElementById('where').textContent,
    document.getElementById('column').textContent]);
  check('a CARD and COLUMN on the printout go to that card and column',
    at[0].startsWith('Card 4 of') && at[1] === 'Column 11', JSON.stringify(at));
  await page.keyboard.type('$rh');
  const fixed = await page.evaluate(() => document.querySelector('#cards li[aria-current]').textContent.trimEnd());
  check('typing punches the card at the column, letters as capitals', fixed === 'A $AL 2 3 $RH 6', fixed);
  await page.click('#submit');
  await page.waitForFunction(() => document.getElementById('later').hidden
    && !document.getElementById('printout').hidden, null, { timeout: 10000 })
    .catch(() => {});
  const again = await page.evaluate(() => document.getElementById('paper').innerText);
  check('the deck resubmitted runs the card repunched',
    !again.includes('CARD 4 COLUMN') && again.includes('A ← 2 3 ⍴ 6'), again.slice(0, 400));
  await page.reload({ waitUntil: 'load' });
  await page.waitForFunction(() => document.getElementById('where')?.textContent, null, { timeout: 20000 })
    .catch(() => {});
  await page.selectOption('#deck', { label: 'Typos' });
  const kept = await page.evaluate(() => document.getElementById('cards').children[3].textContent.trimEnd());
  check('the deck as punched is kept across visits', kept === 'A $AL 2 3 $RH 6', kept);
  await page.click('#feed');
  await page.click('#keys [data-key="NUMERIC"]');
  await page.click('#keys [data-key="0 /"]');
  await page.click('#keys [data-key="0 /"]');
  const keyed = await page.evaluate(() => document.querySelector('#cards li[aria-current]').textContent.trimEnd());
  check('the 029 keys punch: NUMERIC for the upper legend, the lower without it', keyed === '0/', keyed);
  const dim = await page.evaluate(() => [...document.querySelectorAll('#keys [data-key="¢ R"] span')]
    .map((s) => s.classList.contains('dim')).concat(
      document.querySelector('#keys [data-key="PROG ONE"]').classList.contains('dim')));
  check('legends with no code of ours are dimmed, the rest are not, and keys that do nothing here',
    JSON.stringify(dim) === '[true,false,true]', JSON.stringify(dim));
  const total = await page.evaluate(() => document.getElementById('cards').children.length);
  await page.click('#remove');
  const removed = await page.evaluate(() => document.getElementById('cards').children.length);
  check('a card is removed from the deck', removed === total - 1, `${total} then ${removed}`);
  await page.click('#restore');
  const restored = await page.evaluate(() => document.getElementById('cards').children[3].textContent.trimEnd());
  check('Restore puts the deck back as it came', restored === 'A $AL 2 3 $RJ 6', restored);
  const spelled = await page.evaluate(() => document.getElementById('spellings').textContent);
  check('the reference lists the $ spellings', spelled.includes('$RH') && spelled.includes('⍴'), spelled.slice(0, 80));
  // Punching from nothing: a new deck, every idiom, a control card,
  // a spelling chosen from the reference, and the deck run clean.
  const done = () => page.waitForFunction(() => !document.body.dataset.busy, null, { timeout: 20000 });
  await page.selectOption('#deck', { label: 'New deck' });
  await page.click('#restore');
  const begun = await page.evaluate(() => [...document.getElementById('cards').children].map((li) => li.textContent.trimEnd()));
  check('a new deck is its control cards with a blank card between',
    JSON.stringify(begun) === JSON.stringify(['@RUN   USER,ACCOUNT,PROJECT,1,20', '@APL,I', '', '@FIN']), JSON.stringify(begun));
  const idioms = await page.evaluate(() => document.getElementById('idiom').options.length - 1);
  for (let i = 0; i < idioms; i++) {
    await page.selectOption('#idiom', String(i));
    await done();
  }
  await page.evaluate(() => document.querySelector('#spellings [data-spelled="$CM"]').click());
  await done();
  const spelledCard = await page.evaluate(() => document.querySelector('#cards li[aria-current]').textContent.trimEnd());
  check('a spelling chosen from the reference is punched at the punch', spelledCard.endsWith('$CM'), spelledCard);
  const count = await page.evaluate(() => document.getElementById('cards').children.length);
  await page.click('[data-control="@FIN"]');
  await done();
  const fin = await page.evaluate(() => [document.getElementById('cards').children.length,
    document.querySelector('#cards li[aria-current]').textContent.trimEnd()]);
  check('a control card is punched on a card fed in after this one', fin[0] === count + 1 && fin[1] === '@FIN', JSON.stringify(fin));
  await page.click('#remove');
  await page.click('#submit');
  await page.waitForFunction(() => document.getElementById('later').hidden
    && !document.getElementById('printout').hidden, null, { timeout: 10000 }).catch(() => {});
  const ran = await page.evaluate(() => document.getElementById('paper').innerText);
  check('every idiom punched into a new deck runs without an error',
    !ran.includes('ERROR') && ran.includes('HELLO, WORLD') && ran.includes('END OF RUN'), ran.slice(-600));
  check('nothing on the deck page is missing', missed.length === 0, missed.join());
  await context.close();
}

// (E) '95, IBM APL2 on a 3279: the timeline's link reaches apl2.html,
// where a line typed is answered, the palette types its character,
// every Try example runs, the one labeled as an error the only error,
// and a function is defined with the del and called.
{
  const context = await fastContext({ viewport: { width: 1280, height: 900 } });
  const page = await context.newPage();
  const missed = [];
  page.on('response', (r) => { if (r.status() >= 400) missed.push(r.url()); });
  const thrown = [];
  page.on('pageerror', (e) => thrown.push(e.message));
  await page.goto(`${url}?mode=E`, { waitUntil: 'load' });
  await page.waitForURL(/apl2\.html$/, { timeout: 10000 }).catch(() => {});
  await page.waitForSelector('#glyphs button', { timeout: 20000 }).catch(() => {});
  check('the APL2 page starts without a script error', thrown.length === 0, thrown.join(' | '));
  check('mode E is the APL2 page', page.url().endsWith('apl2.html'), page.url());
  check('the APL2 page opens in 3D, the 3279 drawn',
    await page.waitForFunction(() => document.body.classList.contains('model3d')
      && document.getElementById('model').screen, null, { timeout: 30000 }).then(() => true, () => false),
    'not in 3D');
  await page.click('#view');
  const screen = () => page.evaluate(() => document.getElementById('lines').textContent);
  const enter = async (text) => {
    const before = (await screen()).length;
    await page.fill('#input', `      ${text}`);
    await page.press('#input', 'Enter');
    await page.waitForFunction((n) => document.getElementById('lines').textContent.length > n, before,
      { timeout: 20000 }).catch(() => {});
    return (await screen()).slice(before);
  };
  const shown = await enter("(1 2 3) (4 5) 6 (7 8 9 10)");
  check('a nested vector is answered as APL2 displays it',
    shown.includes(' 1 2 3  4 5  6  7 8 9 10 '), JSON.stringify(shown));
  check('and the prompt waits six spaces in',
    await page.inputValue('#input') === '      ', JSON.stringify(await page.inputValue('#input')));
  // Every character (E) reads that a keyboard lacks is on the palette:
  // the lexer's functions and operators (apl-e95-lex token.rs), the
  // arrows, the del and the rest.
  const palette = await page.evaluate(() => [...document.querySelectorAll('#glyphs button')].map((b) => b.textContent).join(''));
  const lacking = [...'+-×÷⌈⌊|*⍟○!~?∧∨⍲⍱<≤=≥>≠⍴⍳,↑↓⌽⊖⍉∊⍋⍒⊥⊤⌹⍎⍕⊂⊃≡⍷/\\⌿⍀¨.∘←→⋄⎕⍞⍝¯∆⍙∇'].filter((c) => !palette.includes(c));
  check('the palette has every character APL2 reads, the del among them', lacking.length === 0, lacking.join(' '));
  // (E)'s keys: Alt, and Alt with Shift, on every key type what the
  // page's table of every key says. A capital with no character of its
  // own types its small letter's, and its cell is blank.
  const codes = [['Backquote', '`'], ...[...'1234567890'].map((d) => [`Digit${d}`, d]),
    ['Minus', '-'], ['Equal', '='], ['BracketLeft', '['], ['BracketRight', ']'],
    ['Semicolon', ';'], ['Quote', "'"], ['Comma', ','], ['Period', '.'], ['Slash', '/'],
    ...[...'QWERTYUIOPASDFGHJKLZXCVBNM'].map((c) => [`Key${c}`, c])];
  const table = Object.fromEntries(await page.evaluate(() => [...document.querySelectorAll('#keyrows tr')]
    .map((r) => [...r.cells].map((c) => c.textContent)).map(([k, a, b]) => [k, [a, b]])));
  const typedBy = async (combo) => {
    await page.fill('#input', '      ');
    await page.press('#input', combo);
    return (await page.inputValue('#input')).slice(6);
  };
  const typed = {};
  const keyWrong = [];
  for (const [code, label] of codes) {
    const [alone, shift] = table[label] ?? ['no row', 'no row'];
    const want = [alone, shift || (/[A-Z]/.test(label) ? alone : '')];
    // Where a key has no character, Alt with it is the browser's own.
    const got = [await typedBy(`Alt+${code}`), want[1] ? await typedBy(`Alt+Shift+${code}`) : ''];
    typed[label] = got;
    if (got.join() !== want.join()) keyWrong.push(`${label}: ${got} not ${want}`);
  }
  check('Alt and Alt Shift on every key type what the table of every key shows',
    keyWrong.length === 0, keyWrong.join(' | '));
  check('times, the right arrow, rotate and log among them',
    typed['='][0] === '×' && typed['['][0] === '→' && typed['5'][1] === '⌽' && typed['8'][1] === '⍟',
    JSON.stringify([typed['='], typed['['], typed['5'], typed['8']]));
  await page.fill('#input', '      ');
  await page.click('#glyphs button >> text=⍴');
  check('the palette types its character',

    await page.inputValue('#input') === '      ⍴', JSON.stringify(await page.inputValue('#input')));
  const names = await page.evaluate(() => [...document.getElementById('try').options].slice(1)
    .map((o) => [o.value, o.textContent]));
  const wrong = [];
  const pictures = [];
  for (const [value, name] of names) {
    await page.selectOption('#try', value);
    const line = await page.inputValue('#input');
    const out = await enter(line.trim());
    const erred = /ERROR/.test(out);
    if (erred !== /is an error/.test(name)) wrong.push(`${name}: ${out.slice(-200)}`);
    // AP 126's example, and GRAPHS', show the graphics field over the
    // screen; a key brings the session back.
    if (await page.isVisible('#graphics')) {
      const drawn = await page.evaluate(() => {
        const c = document.getElementById('graphics');
        const px = c.getContext('2d').getImageData(0, 0, c.width, c.height).data;
        let lit = 0;
        for (let k = 0; k < px.length; k += 4) if (px[k] + px[k + 1] + px[k + 2] > 120) lit++;
        return { name: document.getElementById('try').options[0].text, lit, text: document.getElementById('lines').textContent.slice(-40) };
      });
      drawn.name = name;
      drawn.hint = await page.isVisible('#hint');
      // A Try example chosen while the picture is up returns from it
      // first, so the line chosen is there to enter (the owner found it
      // swallowed).
      await page.selectOption('#try', names[0][0]);
      drawn.back = await page.isHidden('#graphics') && await page.isHidden('#hint')
        && await page.evaluate(() => document.activeElement?.id === 'input');
      drawn.next = await enter((await page.inputValue('#input')).trim());
      pictures.push(drawn);
    }
  }
  const drawn = pictures.find((p) => /AP 126/.test(p.name)) ?? null;
  // GRAPHS, loaded from library 2, draws a line graph and a pie chart.
  const graphs = pictures.filter((p) => /GRAPHS/.test(p.name));
  check('GRAPHS from library 2 draws a line graph and a pie chart on the graphics field',
    graphs.length === 2 && graphs.every((p) => p.lit > 2000 && p.back),
    JSON.stringify(graphs.map(({ name, lit, back }) => ({ name, lit, back }))));
  check('every Try example runs, and only the one labeled as an error errs',
    names.length >= 8 && wrong.length === 0, JSON.stringify(wrong));
  // The last example opens a definition with the del: the line
  // editor's prompt waits, the function is closed and then runs.
  check('the del opens a definition, and the prompt is its first line number',
    await page.inputValue('#input') === '[1]   ', JSON.stringify(await page.inputValue('#input')));
  // The screen is full by now and scrolls, so what is new is read
  // from its end rather than by its length.
  await enter('Z←(+/X)÷⍴X∇');
  await enter('MEAN 1 2 3 4');
  await page.waitForFunction(() => document.getElementById('lines').textContent.endsWith('2.5'), null,
    { timeout: 20000 }).catch(() => {});
  const tail = (await screen()).slice(-60);
  check('a function defined with the del runs',
    tail.includes('[1]   Z←(+/X)÷⍴X∇      MEAN 1 2 3 4') && tail.endsWith('2.5'), JSON.stringify(tail));
  check('AP 126 draws its picture on the graphics field with a hint, and a Try example chosen next returns and runs',
    drawn !== null && /AP 126/.test(drawn.name) && drawn.lit > 200 && drawn.hint && drawn.back
      && drawn.next.includes('1 2 3'), JSON.stringify(drawn));
  // The 3279 in 3D: the model loads, and its screen is the session's,
  // drawn again when a line is entered.
  await page.click('#view');
  await page.waitForFunction(() => document.getElementById('model').screen, null, { timeout: 30000 }).catch(() => {});
  const glass = () => page.evaluate(() => {
    const c = document.getElementById('model').screen;
    if (!c) return null;
    const px = c.getContext('2d').getImageData(0, 0, c.width, c.height).data;
    let lit = 0;
    let sum = 0;
    for (let k = 0; k < px.length; k += 4) {
      if (px[k] + px[k + 1] + px[k + 2] > 120) { lit++; sum = (sum * 31 + k) % 1000000007; }
    }
    return { lit, sum, gl: !!document.querySelector('#model canvas:not([hidden])') };
  });
  const first = await glass();
  await enter('⍳12');
  await page.waitForTimeout(500);
  const then = await glass();
  check('the 3D view shows the 3279, its screen the session drawn again after a line',
    first !== null && first.gl && first.lit > 500 && then.sum !== first.sum && thrown.length === 0,
    JSON.stringify({ first, then, thrown }));
  await page.click('#view');
  check('and 2D brings back the screen alone', await page.isHidden('#model'), '');
  // Workspaces: library 2 ships with the page, library 1 is kept in
  // the browser and is there after a reload. A reload first, so the
  // screen is not full and what is new is read by its length.
  await page.reload({ waitUntil: 'load' });
  await page.waitForSelector('#glyphs button', { timeout: 20000 }).catch(() => {});
  const dialect = await enter(')DIALECT');
  const life = await enter(')LOAD 2 LIFE') + await enter('GLIDER');
  const saved = await enter(')SAVE CHECKWS');
  await page.reload({ waitUntil: 'load' });
  await page.waitForSelector('#glyphs button', { timeout: 20000 }).catch(() => {});
  const listed = await enter(')LIB');
  const loaded = await enter(')LOAD CHECKWS') + await enter('SHOW BOARD');
  const dropped = await enter(')DROP CHECKWS') + await enter(')LIB 1');
  check('the workspace commands: )DIALECT, library 2 loads, and a workspace saved in library 1 is there after a reload',
    dialect.includes("(E) '95") && life.includes('SAVED ') && life.includes('.*......')
      && /\d{4}-\d\d-\d\d \d+\.\d\d\.\d\d \(GMT\)/.test(saved) && listed.includes('CHECKWS')
      && loaded.includes('..*.....') && !dropped.includes('WS NOT FOUND')
      && !dropped.slice(dropped.lastIndexOf(')LIB 1')).includes('CHECKWS'),
    JSON.stringify({ dialect, life, saved, listed, loaded, dropped }));
  check('nothing on the APL2 page is missing', missed.length === 0, missed.join());
  await context.close();
}

const offlineContext = await fastContext();
offline: {
  const context = offlineContext;
  const page = await context.newPage();
  // The page itself: (B)'s 5100 in 3D loads three.js and the model at
  // every reload, which a headless browser draws slowly enough to keep
  // the new build's worker waiting.
  await page.addInitScript(() => localStorage.setItem('apl-5100-view', '2d'));
  await page.goto(url, { waitUntil: 'load' });
  await page.waitForTimeout(3000);
  await settle(page);
  // The footer's build, and the commit and bundle its tooltip adds.
  const built = () => page.evaluate(() => {
    const b = document.getElementById('built');
    return `${b.textContent} ${b.title}`;
  });
  const first = await built();
  await page.waitForTimeout(1500); // the worker's copy is filled on install
  await context.setOffline(true);
  // A reload the browser cannot make at all -- no copy kept -- is a
  // failure to report, not a crash of the check.
  const reload = () => page.reload({ waitUntil: 'load', timeout: 20000 })
    .then(() => '', (error) => String(error).split('\n')[0]);
  const refusedOffline = await reload();
  await settle(page);
  const startedOffline = !refusedOffline && await typing(page).catch(() => false);
  check('with the network off, a reload still starts a session', startedOffline,
    refusedOffline || 'not a session: the page did not load from the kept copy');
  // Nothing below can be checked without a page.
  if (!startedOffline) break offline;
  await send(page, '+/⍳10');
  await send(page, ')LOAD 1 LIFE');
  const offline = await paper(page);
  check('and it computes, and loads a shipped workspace',
    offline.includes('55') && offline.includes('SAVED'), JSON.stringify(offline.slice(-200)));
  check('and the page says it is offline',
    await page.evaluate(() => !document.getElementById('offline').hidden), 'no offline marker');
  await context.setOffline(false);

  // A rebuild underneath: a new version and new build facts, served
  // in place of the old; the same profile reloads without clearing.
  const info = JSON.parse(await readFile(join(ROOT, 'build-info.json'), 'utf8'));
  serving.set('/version.txt', 'feedfacefeedface');
  serving.set('/build-info.json', JSON.stringify({ ...info, version: 'feedfacefeedface', commit: 'rebuilt' }));
  await page.reload({ waitUntil: 'load' });
  await settle(page);
  await page.waitForTimeout(500);
  const second = await built();
  check('a rebuild underneath is what a reload online gets',
    /rebuilt/.test(second) && /feedfacefeedface/.test(second) && second !== first, second);
  check('and the page is marked online again',
    await page.evaluate(() => document.getElementById('offline').hidden), 'still marked offline');
  await page.waitForTimeout(2500); // the new build's worker takes over
  await context.setOffline(true);
  const refusedAgain = await reload();
  await settle(page);
  await page.waitForTimeout(500);
  check('and offline after that it is the new build, not the old copy',
    !refusedAgain && /feedfacefeedface/.test(await built()) && await typing(page), await built());
  const kept = await page.evaluate(async () => (await caches.keys()).filter((k) => k.startsWith('sw-apl-')));
  check('and only the new build is kept', kept.length === 1 && kept[0] === 'sw-apl-feedfacefeedface',
    JSON.stringify(kept));
}
await offlineContext.close();
serving.delete('/version.txt');
serving.delete('/build-info.json');

// 17. (A) prints as the 2741 did: a character at a time, the keyboard
// locked until it is done, and Fast and Sound in the bar, each off at
// first and each remembered.
{
  const context = await browser.newContext();
  const page = await context.newPage();
  await page.goto(`${url}?mode=A`, { waitUntil: 'load' });
  await page.waitForTimeout(3000);
  const unlocked = async (seconds) => {
    for (let i = 0; i < seconds * 4 && !(await typing(page)); i++) await page.waitForTimeout(250);
    return typing(page);
  };
  // It opens on the card that starts the 2741, with sound or without.
  await page.waitForSelector('#start', { timeout: 20000 }).catch(() => {});
  check('(A) opens on the card that starts the 2741', await page.evaluate(() => !!document.getElementById('start')), 'no card');
  await page.click('#start >> text=Start with sound').catch(() => {});
  await unlocked(20);
  const pressed = (name) => page.evaluate((n) => [...document.querySelectorAll('nav.bar button')]
    .find((b) => b.textContent.startsWith(n))?.getAttribute('aria-pressed'), name);
  check('(A) has Fast and Sound in the bar, Sound on and Fast off at first',
    (await pressed('Fast')) === 'false' && (await pressed('Sound')) === 'true',
    `${await pressed('Fast')} ${await pressed('Sound')}`);
  // Sixty characters at fifteen a second take four seconds.
  const full = 'ABCDEFGHIJ'.repeat(6);
  await enterNow(page, "60⍴'ABCDEFGHIJ'");
  await page.waitForTimeout(900);
  const early = await paper(page);
  check('it prints a character at a time, the keyboard locked meanwhile',
    !early.includes(full) && early.includes('ABC') && !(await typing(page)),
    JSON.stringify(early.slice(-80)));
  check('and when it is done the keyboard unlocks',
    (await unlocked(10)) && (await paper(page)).includes(full), JSON.stringify((await paper(page)).slice(-80)));
  // The paper is green-bar, the line being typed is on it, and the
  // type element waits at the typing, six spaces in.
  const sheet = await page.evaluate(() => {
    const paper = document.getElementById('paper');
    const ball = paper.querySelector('.ball');
    return {
      greenbar: document.body.classList.contains('greenbar'),
      typed: paper.contains(document.getElementById('line')),
      x: new DOMMatrix(getComputedStyle(ball).transform).m41,
      caret: document.getElementById('caret').offsetLeft,
    };
  });
  check('(A) prints on green-bar paper, the typing on it',
    sheet.greenbar && sheet.typed, JSON.stringify(sheet));
  check('and the type element waits where the typing goes',
    Math.abs(sheet.x - sheet.caret) < 2, JSON.stringify(sheet));
  // 3D, which (A) opens in: the owner's model of the 2741, drawn by
  // three.js, with Closeup, Half and Full over it; then 2D.
  check('(A) opens in 3D', await page.evaluate(() => document.body.classList.contains('model3d')),
    'opened in 2D');
  await page.waitForFunction(() => document.querySelector('#model canvas')
    || /could not/.test(document.getElementById('model').textContent), null, { timeout: 30000 })
    .catch(() => {});
  const model = await page.evaluate(() => ({
    canvas: !!document.querySelector('#model canvas'),
    said: document.getElementById('model').textContent.slice(0, 120),
    views: [...document.querySelectorAll('#model .zoom button')].map((b) => b.textContent),
    shading: [...document.querySelectorAll('#model .shade button')].map((b) => b.textContent),
    pressed: document.querySelector('#model .shade [aria-pressed="true"]')?.textContent,
    paper: getComputedStyle(document.getElementById('paper')).left,
  }));
  check('(A) in 3D draws the 2741, with Closeup, Half and Full',
    model.canvas && ['Closeup', 'Half', 'Full', '+', '−'].every((v) => model.views.includes(v)), JSON.stringify(model));
  check('with Flat, Flat AO, Lit and Lit AO, Lit AO at first',
    ['Flat', 'Flat AO', 'Lit', 'Lit AO'].every((v) => model.shading.includes(v)) && model.pressed === 'Lit AO',
    JSON.stringify(model));
  await page.click('#model .shade >> text=/^Flat$/');
  check('and a shading chosen is kept', await page.evaluate(() => localStorage.getItem('apl-2741-shading')) === 'flat',
    await page.evaluate(() => localStorage.getItem('apl-2741-shading')));
  await page.click('nav.bar >> text=/^2D$/');
  check('and 2D brings the paper back',
    await page.evaluate(() => document.getElementById('model').hidden
      && !document.body.classList.contains('model3d')), 'still in 3D');
  await page.click('nav.bar >> text=Fast');
  await page.reload({ waitUntil: 'load' });
  await page.waitForSelector('#start', { timeout: 20000 }).catch(() => {});
  await page.click('#start >> text=Start with sound').catch(() => {});
  await unlocked(20);
  check('Fast is remembered', (await pressed('Fast')) === 'true', await pressed('Fast'));
  await send(page, "60⍴'KLMNOPQRST'");
  check('and prints at once', (await paper(page)).includes('KLMNOPQRST'.repeat(6)) && await typing(page),
    JSON.stringify((await paper(page)).slice(-80)));
  await context.close();
}

await browser.close();
server.close();
console.log(failed ? `check-pages: ${failed} failed` : 'check-pages: all passed');
process.exit(failed ? 1 : 0);
