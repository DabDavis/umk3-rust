// The page around the game (web/src/lib.rs): a gate that asks for the
// player's own ROM set, then the game on the canvas. The wasm reads the
// zip here; nothing is uploaded. What the wasm calls back is umk3Page:
// its status line, sound, the CMOS to keep, and its stopping.
import init, { start, frames, perf } from './umk3.js';

const $ = (id) => document.getElementById(id);
const status = (t) => { $('status').textContent = t; };

// ---- sound: an AudioContext made on the Start click (a page may only
// start sound from a user's gesture), fed through an AudioWorklet (sound.js).
let audio = null;
function startAudio() {
  if (audio) return;
  let ctx;
  try {
    ctx = new AudioContext({ latencyHint: 'interactive' });
  } catch {
    return;
  }
  audio = { ctx, node: null };
  ctx.audioWorklet.addModule(new URL('sound.js', import.meta.url)).then(() => {
    const node = new AudioWorkletNode(ctx, 'umk3-out', { numberOfInputs: 0, outputChannelCount: [2] });
    node.connect(ctx.destination);
    audio.node = node;
  }).catch((e) => console.warn(`no sound: ${e}`));
}
for (const ev of ['pointerdown', 'keydown']) {
  addEventListener(ev, () => { if (audio && audio.ctx.state === 'suspended') audio.ctx.resume().catch(() => {}); });
}

// ---- the CMOS (settings, audits, high scores), kept in localStorage.
const CMOS_KEY = 'umk3-cmos';
const toB64 = (u8) => {
  let s = '';
  for (let i = 0; i < u8.length; i += 0x8000) s += String.fromCharCode.apply(null, u8.subarray(i, i + 0x8000));
  return btoa(s);
};
const fromB64 = (b) => Uint8Array.from(atob(b), (c) => c.charCodeAt(0));
function keptCmos() {
  try {
    const b = localStorage.getItem(CMOS_KEY);
    return b ? fromB64(b) : undefined;
  } catch {
    return undefined;
  }
}

// ---- vector mode's Web Workers (vworker.js): sprites made off the game's
// thread, by up to four workers in turn. vecPost is false once the workers
// have failed (the game then makes them itself); vecTake gives one result,
// or an empty array.
const VWORKERS = Math.max(1, Math.min(4, (navigator.hardwareConcurrency || 2) - 1));
let vworkers = null;
let vnext = 0;
let vbroken = false;
const vdone = [];
const vstats = { posted: 0, got: 0, workers: 0 };
function vecPost(lo, hi, w, h, idx, pal) {
  if (vbroken) return false;
  try {
    if (!vworkers) {
      vworkers = [];
      for (let n = 0; n < VWORKERS; n++) {
        const wk = new Worker(new URL('vworker.js', import.meta.url), { type: 'module' });
        wk.onmessage = (e) => { vstats.got++; vdone.push(e.data); };
        wk.onerror = (e) => { console.warn(`vector worker failed: ${e.message || e}`); vbroken = true; };
        vworkers.push(wk);
      }
      vstats.workers = VWORKERS;
    }
    // views into the wasm's memory: copied, then handed over
    const i = idx.slice();
    const p = pal.slice();
    vworkers[vnext].postMessage({ lo, hi, w, h, idx: i, pal: p }, [i.buffer, p.buffer]);
    vnext = (vnext + 1) % vworkers.length;
    vstats.posted++;
    return true;
  } catch (e) {
    console.warn(`vector worker: ${e}`);
    vbroken = true;
    return false;
  }
}

window.umk3Page = {
  vecPost,
  vecTake: () => vdone.shift() ?? new Uint32Array(0),
  vecBroken: () => vbroken,
  // for checking: jobs posted to the worker, results back, whether it failed
  vecStats: () => ({ ...vstats, broken: vbroken }),
  status,
  frames: () => frames(),
  // for checking: where the time went since the last call (ms)
  perf: () => JSON.parse(perf()),
  // a view into the wasm's memory: copied before it is sent
  sound: (s) => { if (audio && audio.node) { const c = new Float32Array(s); audio.node.port.postMessage(c, [c.buffer]); } },
  saveCmos: (d) => { try { localStorage.setItem(CMOS_KEY, toB64(d)); } catch (e) { console.warn(`CMOS not kept: ${e}`); } },
  stopped: (why) => {
    $('notice-text').textContent = `The game stopped: ${why}`;
    $('notice').hidden = false;
  },
};
$('notice-reload').onclick = () => location.reload();

// ---- custom levels from the level editor (levels.html keeps them as
// patch text): one may play in place of the stage it was made from.
const customs = (() => { try { return JSON.parse(localStorage.getItem('umk3-custom-levels')) || []; } catch { return []; } })();
if (customs.length) {
  for (const c of customs) $('level').appendChild(new Option(`${c.name} (in place of stage ${c.base.toString(16).toUpperCase().padStart(2, '0')})`, c.key));
  $('level-row').hidden = false;
}
const levelPatch = () => (customs.find((c) => c.key === $('level').value) || {}).patch;

// ---- remembered ROM sets: a File System Access handle in IndexedDB
// (Chromium), never the file itself.
const canRemember = typeof window.showOpenFilePicker === 'function' && typeof indexedDB !== 'undefined';
function handleStore(mode, fn) {
  return new Promise((done) => {
    let open;
    try { open = indexedDB.open('umk3-roms', 1); } catch { return done(null); }
    open.onupgradeneeded = () => open.result.createObjectStore('handles');
    open.onerror = () => done(null);
    open.onsuccess = () => {
      const db = open.result;
      try {
        const tx = db.transaction('handles', mode);
        const q = fn(tx.objectStore('handles'));
        tx.oncomplete = () => { db.close(); done(q.result === undefined ? null : q.result); };
        tx.onerror = tx.onabort = () => { db.close(); done(null); };
      } catch { db.close(); done(null); }
    };
  });
}
const keptHandle = () => handleStore('readonly', (s) => s.get('zip'));
const keepHandle = (h) => handleStore('readwrite', (s) => s.put(h, 'zip'));
const forgetHandle = () => handleStore('readwrite', (s) => s.delete('zip'));

let picked = null; // a File, or a FileSystemFileHandle
const go = $('go');
let wasmReady = false;
const update = () => {
  go.disabled = !wasmReady || !picked;
  go.textContent = wasmReady ? 'Start' : 'Loading…';
};

$('zip').addEventListener('change', () => {
  picked = $('zip').files[0] || null;
  $('again-row').hidden = true;
  $('zip-what').textContent = picked ? `${picked.name}, ${(picked.size / 1048576).toFixed(1)} MB` : '';
  update();
});

if (canRemember) {
  $('remember-row').hidden = false;
  keptHandle().then((h) => {
    if (!h) return;
    $('remember').checked = true;
    $('again').textContent = `Start with ${h.name} (remembered)`;
    $('again-row').hidden = false;
    picked = h;
    update();
    $('again').onclick = () => $('gate').requestSubmit();
  });
  // ticked: the file is chosen through the picker that gives a handle
  $('zip').addEventListener('click', async (e) => {
    if (!$('remember').checked) return;
    e.preventDefault();
    try {
      const [h] = await showOpenFilePicker({ types: [{ description: 'ROM set', accept: { 'application/zip': ['.zip'] } }] });
      picked = h;
      await keepHandle(h);
      $('zip-what').textContent = `${h.name} (remembered)`;
      $('again-row').hidden = true;
      update();
    } catch { /* cancelled */ }
  });
  $('remember').addEventListener('change', () => { if (!$('remember').checked) forgetHandle(); });
}

async function fileOf(p) {
  if (p instanceof File) return p;
  if ((await p.queryPermission({ mode: 'read' })) !== 'granted' && (await p.requestPermission({ mode: 'read' })) !== 'granted') {
    throw new Error('the browser was not allowed to read the remembered ROM set: choose it again');
  }
  return p.getFile();
}

$('gate').addEventListener('submit', async (e) => {
  e.preventDefault();
  if (go.disabled) return;
  $('error').textContent = '';
  go.disabled = true;
  go.textContent = 'Starting…';
  startAudio();
  try {
    const zip = new Uint8Array(await (await fileOf(picked)).arrayBuffer());
    const f2 = $('zip2').files[0];
    const zip2 = f2 ? new Uint8Array(await f2.arrayBuffer()) : undefined;
    start(zip, zip2, keptCmos(), $('wide').checked, false, levelPatch());
    document.body.classList.add('playing');
    $('umk3').focus();
  } catch (err) {
    $('error').textContent = String(err && err.message ? err.message : err);
    update();
  }
});

// double-click: full screen
$('umk3').addEventListener('dblclick', () => {
  if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
  else document.documentElement.requestFullscreen().catch(() => {});
});

init().then(() => {
  wasmReady = true;
  status('');
  update();
}).catch((e) => {
  status(`The game did not load: ${e}. A browser from 2025 or later is needed (WebAssembly exception handling).`);
});
