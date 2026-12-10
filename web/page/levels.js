// The level viewer: the stages' background layers, each module drawn
// whole by the wasm (level_open / level_picture) from the player's own ROM
// set, read here and never uploaded. The game's page keeps a remembered
// ROM set's handle in IndexedDB; it is offered here too.
import init, { level_open, level_picture } from './umk3.js';

const $ = (id) => document.getElementById(id);
// (The wasm's imports from the game's page: unused here.)
window.umk3Page = {
  status: () => {}, sound: () => {}, saveCmos: () => {}, stopped: () => {},
  vecPost: () => {}, vecTake: () => new Uint32Array(0), vecBroken: () => true,
};

// ---- the ROM set
function keptHandle() {
  return new Promise((done) => {
    if (typeof indexedDB === 'undefined') return done(null);
    let open;
    try { open = indexedDB.open('umk3-roms', 1); } catch { return done(null); }
    open.onupgradeneeded = () => open.result.createObjectStore('handles');
    open.onerror = () => done(null);
    open.onsuccess = () => {
      const db = open.result;
      try {
        const q = db.transaction('handles', 'readonly').objectStore('handles').get('zip');
        q.onsuccess = () => { db.close(); done(q.result || null); };
        q.onerror = () => { db.close(); done(null); };
      } catch { db.close(); done(null); }
    };
  });
}
async function fileOf(p) {
  if (p instanceof File) return p;
  if ((await p.queryPermission({ mode: 'read' })) !== 'granted' && (await p.requestPermission({ mode: 'read' })) !== 'granted') {
    throw new Error('the browser was not allowed to read the remembered ROM set: choose it again');
  }
  return p.getFile();
}

let picked = null;
let ready = false;
const update = () => {
  $('go').disabled = !ready || !picked;
  $('go').textContent = ready ? 'Open' : 'Loading…';
};
$('zip').addEventListener('change', () => { picked = $('zip').files[0] || null; update(); });
keptHandle().then((h) => {
  if (!h) return;
  $('again').hidden = false;
  $('again').textContent = `Open ${h.name} (remembered)`;
  $('again').onclick = () => { picked = h; $('open').requestSubmit(); };
});

$('open').addEventListener('submit', async (e) => {
  e.preventDefault();
  if (!ready || !picked) return;
  $('error').textContent = '';
  $('go').disabled = true;
  $('go').textContent = 'Reading…';
  try {
    const zip = new Uint8Array(await (await fileOf(picked)).arrayBuffer());
    const f2 = $('zip2').files[0];
    const zip2 = f2 ? new Uint8Array(await f2.arrayBuffer()) : undefined;
    stages = JSON.parse(level_open(zip, zip2));
    $('gate').hidden = true;
    $('app').hidden = false;
    showStages();
  } catch (err) {
    $('error').textContent = String(err && err.message ? err.message : err);
    update();
  }
});

// ---- the viewer
let stages = [];
let stage = null;   // the stage shown
let layers = [];    // its layers: {slot, module, x, y, w, h, x0, y0, blocks, canvas, alpha, hidden}
let sel = null;     // the layer picked
let view = 'scene';
let screenW = 400;
const SCREEN_H = 254;
const pictures = new Map(); // module -> picture

function picture(module) {
  if (pictures.has(module)) return pictures.get(module);
  const b = level_picture(module);
  let p = null;
  if (b.length >= 20) {
    const d = new DataView(b.buffer, b.byteOffset, 20);
    const [w, h, x0, y0, blocks] = [0, 4, 8, 12, 16].map((o) => d.getInt32(o, true));
    const rgba = new Uint8ClampedArray(b.buffer, b.byteOffset + 20, w * h * 4);
    const c = document.createElement('canvas');
    c.width = w;
    c.height = h;
    c.getContext('2d').putImageData(new ImageData(rgba, w, h), 0, 0);
    p = { w, h, x0, y0, blocks, canvas: c, alpha: rgba.filter((_, i) => i % 4 === 3) };
  }
  pictures.set(module, p);
  return p;
}

function hex2(n) { return n.toString(16).toUpperCase().padStart(2, '0'); }

function showStages() {
  const s = $('stages');
  s.innerHTML = '';
  for (const st of stages) {
    const o = document.createElement('option');
    o.value = st.id;
    o.textContent = `${hex2(st.id)}  ${st.name || '(unnamed)'}`;
    s.appendChild(o);
  }
  const want = parseInt((location.hash.match(/stage=([0-9a-f]+)/i) || [])[1], 16);
  s.value = stages.some((x) => x.id === want) ? want : stages[0].id;
  s.onchange = () => pick(+s.value);
  pick(+s.value);
}

function pick(id) {
  stage = stages.find((x) => x.id === id);
  history.replaceState(null, '', `#stage=${hex2(id)}`);
  layers = stage.layers.map((l) => ({ ...l, ...(picture(l.module) || { w: 0, h: 0, x0: 0, y0: 0, blocks: 0, canvas: null }), hidden: false }));
  sel = null;
  $('sx').value = 500;
  $('sy').value = 0;
  listLayers();
  draw();
}

function listLayers() {
  const box = $('layers');
  box.innerHTML = '';
  for (const l of layers) {
    const d = document.createElement('div');
    d.className = 'layer' + (l === sel ? ' sel' : '');
    const eye = document.createElement('button');
    eye.textContent = l.hidden ? '—' : '👁';
    eye.title = l.hidden ? 'Show' : 'Hide';
    eye.onclick = (e) => { e.stopPropagation(); l.hidden = !l.hidden; listLayers(); draw(); };
    const t = document.createElement('div');
    t.innerHTML = `Layer ${l.slot}<small>module ${l.module}, ${l.w}×${l.h}, ${l.blocks} blocks${l.x || l.y ? `, at ${l.x},${l.y}` : ''}</small>`;
    const solo = document.createElement('button');
    solo.textContent = 'solo';
    solo.title = 'Show this layer alone';
    solo.onclick = (e) => { e.stopPropagation(); const alone = layers.every((o) => o === l || o.hidden); for (const o of layers) o.hidden = alone ? false : o !== l; listLayers(); draw(); };
    d.append(eye, t, solo);
    d.onclick = () => { sel = sel === l ? null : l; listLayers(); draw(); };
    box.appendChild(d);
  }
}

// Each layer's place on screen: the stage's place for its module, minus
// its scroll. A layer scrolls across its own width (wider layers faster:
// parallax), all of them from their left ends to their right ends
// together; taller than the screen, likewise up and down.
function extent() {
  let w = 0, h = 0;
  for (const l of layers) {
    w = Math.max(w, l.x + l.x0 + l.w);
    h = Math.max(h, l.y + l.y0 + l.h);
  }
  return { w, h };
}
function placeOf(l, vw, vh) {
  const tx = +$('sx').value / 1000, ty = +$('sy').value / 1000;
  const sx = Math.max(0, l.x + l.x0 + l.w - vw) * tx;
  const sy = Math.max(0, l.y + l.y0 + l.h - vh) * ty;
  return { x: Math.round(l.x + l.x0 - sx), y: Math.round(l.y + l.y0 - sy) };
}

function draw() {
  const wrap = $('stage-wrap');
  const whole = view === 'whole';
  wrap.classList.toggle('list', whole);
  $('widths').hidden = whole;
  $('sx-grp').hidden = whole || screenW === 0;
  const ext = extent();
  $('sy-grp').hidden = whole || ext.h <= SCREEN_H + 64;
  if (whole) return drawWhole();
  const vw = screenW || ext.w;
  const vh = SCREEN_H;
  let c = $('scene');
  if (!c) { wrap.innerHTML = '<canvas id="scene"></canvas>'; c = $('scene'); hookScene(c); }
  c.width = vw;
  c.height = vh;
  const g = c.getContext('2d');
  g.fillStyle = '#000';
  g.fillRect(0, 0, vw, vh);
  // (Higher slots further back: drawn first.)
  for (const l of [...layers].sort((a, b) => b.slot - a.slot)) {
    if (l.hidden || !l.canvas) continue;
    const p = placeOf(l, vw, vh);
    g.drawImage(l.canvas, p.x, p.y);
    if (l === sel) {
      g.strokeStyle = '#d9a441';
      g.lineWidth = 1;
      g.strokeRect(p.x + 0.5, p.y + 0.5, l.w - 1, l.h - 1);
    }
  }
  scale(c, vw, vh);
}

function scale(c, w, h) {
  const z = +$('zoom').value;
  const wrap = $('stage-wrap');
  const fit = Math.max(1, Math.min((wrap.clientWidth - 20) / w, (wrap.clientHeight - 20) / h));
  const s = z || fit;
  c.style.width = `${Math.floor(w * s)}px`;
  c.style.height = `${Math.floor(h * s)}px`;
}

function drawWhole() {
  const wrap = $('stage-wrap');
  wrap.innerHTML = '';
  const z = +$('zoom').value || 1;
  for (const l of layers) {
    if (l.hidden || !l.canvas) continue;
    const d = document.createElement('div');
    d.className = 'whole';
    d.innerHTML = `<div>Layer ${l.slot} · module ${l.module} · ${l.w}×${l.h} · ${l.blocks} blocks</div>`;
    const c = document.createElement('canvas');
    c.width = l.w;
    c.height = l.h;
    c.getContext('2d').drawImage(l.canvas, 0, 0);
    c.style.width = `${l.w * z}px`;
    c.style.height = `${l.h * z}px`;
    c.onmousemove = (e) => {
      const r = c.getBoundingClientRect();
      const x = Math.floor((e.clientX - r.left) / r.width * l.w), y = Math.floor((e.clientY - r.top) / r.height * l.h);
      $('info').textContent = `layer ${l.slot}  module ${l.module}  column ${x + l.x0}  row ${y + l.y0}`;
    };
    d.appendChild(c);
    wrap.appendChild(d);
  }
}

// Drag to scroll; the layer under the pointer in the info line.
function hookScene(c) {
  let drag = null;
  c.addEventListener('pointerdown', (e) => {
    drag = { x: e.clientX, y: e.clientY, sx: +$('sx').value, sy: +$('sy').value };
    c.setPointerCapture(e.pointerId);
    c.classList.add('drag');
  });
  c.addEventListener('pointerup', () => { drag = null; c.classList.remove('drag'); });
  c.addEventListener('pointermove', (e) => {
    const r = c.getBoundingClientRect();
    const k = c.width / r.width;
    if (drag) {
      const ext = extent();
      const vw = screenW || ext.w;
      // (Dragged by the front layer's speed: the widest.)
      const span = Math.max(1, ext.w - vw), spanY = Math.max(1, ext.h - SCREEN_H);
      $('sx').value = Math.max(0, Math.min(1000, drag.sx - (e.clientX - drag.x) * k / span * 1000));
      $('sy').value = Math.max(0, Math.min(1000, drag.sy - (e.clientY - drag.y) * k / spanY * 1000));
      draw();
      return;
    }
    const px = Math.floor((e.clientX - r.left) * k), py = Math.floor((e.clientY - r.top) * k);
    const vw = c.width, vh = c.height;
    for (const l of [...layers].sort((a, b) => a.slot - b.slot)) {
      if (l.hidden || !l.canvas) continue;
      const p = placeOf(l, vw, vh);
      const x = px - p.x, y = py - p.y;
      if (x >= 0 && y >= 0 && x < l.w && y < l.h && l.alpha[y * l.w + x]) {
        $('info').textContent = `layer ${l.slot}  module ${l.module}  column ${x + l.x0}  row ${y + l.y0}`;
        return;
      }
    }
    $('info').textContent = '';
  });
}

for (const b of document.querySelectorAll('[data-view]')) {
  b.onclick = () => {
    view = b.dataset.view;
    for (const o of document.querySelectorAll('[data-view]')) o.classList.toggle('on', o === b);
    draw();
  };
}
for (const b of document.querySelectorAll('[data-w]')) {
  b.onclick = () => {
    screenW = +b.dataset.w;
    for (const o of document.querySelectorAll('[data-w]')) o.classList.toggle('on', o === b);
    draw();
  };
}
$('zoom').onchange = draw;
$('sx').oninput = draw;
$('sy').oninput = draw;
addEventListener('resize', () => { if (stage) draw(); });
hookScene($('scene'));

init().then(() => { ready = true; update(); }).catch((e) => {
  $('error').textContent = `The viewer did not load: ${e}`;
});
