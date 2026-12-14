// The page around the game (web/src/lib.rs): a gate that asks for the
// player's own ROM set, then the game on the canvas. The wasm reads the
// zip here; nothing is uploaded. What the wasm calls back is umk3Page:
// its status line, sound, the CMOS to keep, and its stopping.
import * as report from './report.js';
import init, { start, frames, perf, net_stats, pause, report_state } from './umk3.js';
import * as net from './net.js';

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

// ---- gamepads, read here (the wasm asks padBits() each frame): the
// browser's standard layout when it gives one, else the Linux Xbox driver's
// order (buttons A B X Y LB RB Back Start, axes LX LY LT RX RY RT, d-pad
// as axes 6/7 or a hat axis), which most pads the browser leaves unmapped
// follow. What each button does is app/src/input.rs's Controls.
const UP = 1, DOWN = 2, LEFT = 4, RIGHT = 8;
const UNMAPPED = { 6: 8, 7: 9, 9: 10, 10: 11, 8: 16 }; // its buttons' numbers in the standard layout
const CONTROLS_KEY = 'umk3-controls';
const padSeen = new Map();
const showPads = new URLSearchParams(location.search).has('pads');
let padNote = 0;
function padLine(t) {
  const el = $('pads');
  el.textContent = t;
  el.hidden = !t;
  clearTimeout(padNote);
  if (t && !showPads) padNote = setTimeout(() => { el.hidden = true; }, 8000);
}
// A pad's stick (the first four control bits; the right stick's above) and its buttons, a bit each
// by the standard layout's numbers (not the d-pad's; past 15 a pad's own).
function padRead(p) {
  const on = (i) => { const b = p.buttons[i]; return !!b && (b.pressed || b.value > 0.5); };
  const ax = (i) => p.axes[i] ?? 0;
  const standard = p.mapping === 'standard';
  let bits = 0, buttons = 0;
  for (let i = 0; i < p.buttons.length; i++) {
    if (!on(i)) continue;
    if (standard && i >= 12 && i <= 15) bits |= [UP, DOWN, LEFT, RIGHT][i - 12];
    else {
      const n = standard || i < 6 ? i : UNMAPPED[i] ?? i + 5;
      if (n < 32) buttons |= 1 << n;
    }
  }
  if (p.mapping !== 'standard') {
    // Triggers as axes (resting at -1, or at 0 before first touched).
    if (p.axes.length >= 6 && ax(2) > 0.3) buttons |= 1 << 6;
    if (p.axes.length >= 6 && ax(5) > 0.3) buttons |= 1 << 7;
    if (p.axes.length >= 8) {
      if (ax(6) < -0.5) bits |= LEFT;
      if (ax(6) > 0.5) bits |= RIGHT;
      if (ax(7) < -0.5) bits |= UP;
      if (ax(7) > 0.5) bits |= DOWN;
    }
    // A hat: one axis stepping -1 (up) to 1 by sevenths clockwise; at
    // rest past 1 (some browsers give 1.29).
    for (let i = 0; i < p.axes.length; i++) {
      const v = ax(i);
      if (padSeen.get(p.index)?.hat !== i || v > 1.01 || v < -1.01) continue;
      const k = Math.round((v + 1) * 3.5);
      bits |= [UP, UP | RIGHT, RIGHT, RIGHT | DOWN, DOWN, DOWN | LEFT, LEFT, UP | LEFT][k] ?? 0;
    }
  }
  if (ax(0) < -0.5) bits |= LEFT;
  if (ax(0) > 0.5) bits |= RIGHT;
  if (ax(1) < -0.5) bits |= UP;
  if (ax(1) > 0.5) bits |= DOWN;
  // The right stick, twelve bits up (practice's other side): axes 2 and 3
  // in the standard layout, 3 and 4 in Xbox order (2 a trigger).
  const [rx, ry] = standard ? [2, 3] : p.axes.length >= 5 ? [3, 4] : [-1, -1];
  const hat = padSeen.get(p.index)?.hat;
  if (rx >= 0 && hat !== rx && hat !== ry) {
    if (ax(rx) < -0.5) bits |= LEFT << 12;
    if (ax(rx) > 0.5) bits |= RIGHT << 12;
    if (ax(ry) < -0.5) bits |= UP << 12;
    if (ax(ry) > 0.5) bits |= DOWN << 12;
  }
  return [bits, buttons >>> 0];
}
function padsRead() {
  const pads = [...(navigator.getGamepads ? navigator.getGamepads() : [])].filter((p) => p && p.connected);
  for (const p of pads) {
    if (!padSeen.has(p.index)) {
      // (A hat axis rests outside -1..1.)
      const hat = p.mapping === 'standard' ? -1 : p.axes.findIndex((v) => v > 1.1);
      padSeen.set(p.index, { hat });
      padLine(`Gamepad ${padSeen.size}: ${p.id} (${p.mapping === 'standard' ? 'standard layout' : 'not mapped by the browser: Xbox order assumed'})`);
    }
  }
  const bits = pads.slice(0, 2).map(padRead);
  if (showPads && pads.length) {
    padLine(pads.map((p, n) => `P${n + 1} ${p.id} [${p.mapping || 'unmapped'}] buttons ${p.buttons.map((b, i) => (b.pressed || b.value > 0.5) ? i : null).filter((x) => x !== null).join(',') || '-'} axes ${p.axes.map((v) => v.toFixed(2)).join(' ')}`).join(' | '));
  }
  return [...(bits[0] ?? [0, 0]), ...(bits[1] ?? [0, 0])];
}
window.addEventListener('gamepaddisconnected', (e) => { padSeen.delete(e.gamepad.index); });

report.useGame({ running: () => document.body.classList.contains('playing'), state: () => report_state(), pause: (on) => pause(on) });

// Wide screen (16:9) or the arcade's 4:3: the game's options switch it.
const WIDE_KEY = 'umk3-wide';
const loadWide = () => { try { return localStorage.getItem(WIDE_KEY) !== '0'; } catch { return true; } };

const DIFFICULTY_KEY = 'umk3-difficulty';

window.umk3Page = {
  loadDifficulty: () => { try { return ({ easy: -1, hard: 1 })[localStorage.getItem(DIFFICULTY_KEY)] ?? 0; } catch { return 0; } },
  saveDifficulty: (v) => { try { localStorage.setItem(DIFFICULTY_KEY, ['easy', 'normal', 'hard'][v + 1]); } catch { /* not kept */ } },
  saveWide: (on) => { try { localStorage.setItem(WIDE_KEY, on ? '1' : '0'); } catch { /* not kept */ } },
  padBits: () => (report.reporting() ? [0, 0, 0, 0] : padsRead()),
  loadControls: () => { try { return localStorage.getItem(CONTROLS_KEY) || ''; } catch { return ''; } },
  saveControls: (t) => { try { localStorage.setItem(CONTROLS_KEY, t); } catch (e) { console.warn(`controls not kept: ${e}`); } },
  // (These are called from inside the game's frame: what they do comes after.)
  netOpen: () => { queueMicrotask(() => net.openLobby()); },
  lobbyDo: (json) => net.lobbyDo(json),
  netOver: (w) => { queueMicrotask(() => net.netOver(w)); },
  netSend: (p) => net.netSend(p),
  netEnded: (why) => { queueMicrotask(() => net.end(why)); },
  // for checking
  netStats: () => JSON.parse(net_stats() || 'null'),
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
$('notice-report').onclick = () => report.openReport($('notice-text').textContent);

// ---- custom levels from the level editor (levels.html keeps them as
// patch text): one may play in place of the stage it was made from.
// Ready-made ones (made from the player's ROM at start: level.rs PRESETS)
// come first.
const presets = [{ key: 'preset:blue-subway', name: 'Blue Subway', place: 'the Subway', patch: 'preset blue-subway' }];
const customs = (() => { try { return JSON.parse(localStorage.getItem('umk3-custom-levels')) || []; } catch { return []; } })();
for (const c of presets) $('level').appendChild(new Option(`${c.name} (in place of ${c.place})`, c.key));
for (const c of customs) $('level').appendChild(new Option(`${c.name} (in place of stage ${c.base.toString(16).toUpperCase().padStart(2, '0')})`, c.key));
$('level-row').hidden = false;
{
  const kept = localStorage.getItem('umk3-level-choice');
  if (kept && [...$('level').options].some((o) => o.value === kept)) $('level').value = kept;
  $('level').onchange = () => localStorage.setItem('umk3-level-choice', $('level').value);
}
const levelPatch = () => [...presets, ...customs].find((c) => c.key === $('level').value)?.patch;

// ---- remembered ROM sets, in IndexedDB: a File System Access handle where
// the browser has them (Chromium on computers), else the file itself
// (phones, other browsers, the installed app). Kept on the device only.
const canHandle = typeof window.showOpenFilePicker === 'function';
const canRemember = typeof indexedDB !== 'undefined';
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
const keptHandle = (k = 'zip') => handleStore('readonly', (s) => s.get(k));
const keepHandle = (h, k = 'zip') => handleStore('readwrite', (s) => s.put(h, k));
const forgetHandle = () => handleStore('readwrite', (s) => { s.delete('zip2'); return s.delete('zip'); });
// (A file kept as itself: the second chip set too, so a split set needs no choosing.)
const keepFiles = () => {
  if (!$('remember').checked || !(picked instanceof File)) return;
  keepHandle(picked).then((r) => { if (r === null) console.warn('ROM set not kept'); });
  const f2 = $('zip2').files[0];
  if (f2) keepHandle(f2, 'zip2');
};
let keptZip2 = null;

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
  keepFiles();
  update();
});
$('zip2').addEventListener('change', keepFiles);

if (canRemember) {
  $('remember-row').hidden = false;
  Promise.all([keptHandle(), keptHandle('zip2')]).then(([h, h2]) => {
    if (!h) return;
    keptZip2 = h2 instanceof File ? h2 : null;
    $('remember').checked = true;
    $('again').textContent = `Start with ${h.name} (remembered)`;
    $('again-row').hidden = false;
    picked = h;
    update();
    $('again').onclick = () => $('gate').requestSubmit();
  });
  // ticked, where there are handles: the file is chosen through the picker that gives one
  if (canHandle) {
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
  }
  $('remember').addEventListener('change', () => {
    if ($('remember').checked) keepFiles();
    else { forgetHandle(); keptZip2 = null; }
  });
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
    const f2 = $('zip2').files[0] || keptZip2;
    const zip2 = f2 ? new Uint8Array(await f2.arrayBuffer()) : undefined;
    start(zip, zip2, keptCmos(), loadWide(), false, levelPatch());
    document.body.classList.add('playing');
    $('umk3').focus();
    net.invited();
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

// ---- installing as an app (app/manifest.json; sw.js keeps the files for
// playing with no network)
if ('serviceWorker' in navigator && location.protocol !== 'file:') {
  navigator.serviceWorker.register('./sw.js').catch((e) => console.warn(`no service worker: ${e}`));
}
{
  const installed = () => matchMedia('(display-mode: standalone), (display-mode: fullscreen)').matches || navigator.standalone === true;
  let asked = null;
  addEventListener('beforeinstallprompt', (e) => {
    e.preventDefault();
    asked = e;
    $('install-row').hidden = false;
  });
  $('install').onclick = async () => {
    if (!asked) return;
    asked.prompt();
    await asked.userChoice.catch(() => {});
    asked = null;
    $('install-row').hidden = true;
  };
  addEventListener('appinstalled', () => { $('install-row').hidden = true; });
  // iPhone and iPad: no prompt to offer, only the Share menu
  if (!installed() && /iPhone|iPad|iPod/.test(navigator.userAgent)) $('install-ios').hidden = false;
}
