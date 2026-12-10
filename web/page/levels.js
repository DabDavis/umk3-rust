// The level viewer: the stages' background layers, each module drawn
// whole by the wasm (level_open / level_picture) from the player's own ROM
// set, read here and never uploaded. The game's page keeps a remembered
// ROM set's handle in IndexedDB; it is offered here too.
import init, { level_open, level_picture, level_blocks, level_edit_begin, level_set_block, level_undo, level_patch, level_load_patch } from './umk3.js';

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
    // (Edits kept in this browser from last time: put back.)
    const kept = localStorage.getItem(PATCH_KEY);
    if (kept) {
      try { const n = level_load_patch(kept); edits(n ? `Your edits from last time are back (${n} words).` : ''); } catch (err) { edits(`Your kept edits did not load: ${err}`); }
    } else edits('');
    $('gate').hidden = true;
    $('app').hidden = false;
    showStages();
  } catch (err) {
    $('error').textContent = String(err && err.message ? err.message : err);
    update();
  }
});

// ---- edits: kept in this browser as patch text after each one; saved
// to a file, loaded from one.
const PATCH_KEY = 'umk3-level-patch';
function edits(note) {
  const text = level_patch();
  const n = text.split('\n').filter((l) => l && !l.startsWith('#')).length;
  try { if (n) localStorage.setItem(PATCH_KEY, text); else localStorage.removeItem(PATCH_KEY); } catch { /* full */ }
  $('edit-count').textContent = n ? `${n} ROM words changed` : 'No edits';
  $('save').disabled = $('revert').disabled = !n;
  if (note !== undefined) $('edit-note').textContent = note;
}
function reloadAll() {
  pictures.clear();
  for (const l of layers) refresh(l);
  listLayers();
  draw();
}
$('undo').onclick = () => undo();
function undo() {
  const m = level_undo();
  if (!m) return edits('Nothing to undo.');
  block = -1;
  reloadAll();
  edits('');
}
$('save').onclick = () => {
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([level_patch()], { type: 'text/plain' }));
  a.download = 'umk3-level-patch.txt';
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
};
$('load').onchange = async () => {
  const f = $('load').files[0];
  if (!f) return;
  try {
    const n = level_load_patch(await f.text());
    block = -1;
    reloadAll();
    edits(`Loaded ${f.name}: ${n} words.`);
  } catch (err) { edits(`${f.name} did not load: ${err}`); }
  $('load').value = '';
};
$('revert').onclick = () => {
  if (!confirm('Drop every edit?')) return;
  level_load_patch('');
  block = -1;
  reloadAll();
  edits('Back to the ROM as it is.');
};

// ---- the viewer
let stages = [];
let stage = null;   // the stage shown
let layers = [];    // its layers: {slot, module, x, y, w, h, x0, y0, blocks, canvas, alpha, hidden}
let sel = null;     // the layer picked
let block = -1;     // the block picked in it (its index in the module), -1 none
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
    // (Which block drew each pixel: index in the module + 1, 0 none.)
    const o = b.byteOffset + 20 + w * h * 4;
    const owner = new Uint16Array(b.buffer.slice(o, o + w * h * 2));
    p = { w, h, x0, y0, blocks, canvas: c, owner, list: null };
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
  block = -1;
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
    d.onclick = () => { sel = sel === l ? null : l; block = -1; listLayers(); draw(); };
    box.appendChild(d);
  }
  showBlock();
}

// ---- blocks: picked by a click on a pixel (the block that drew it), or
// stepped through with the buttons / [ and ].
// Layer `l`'s picture made again (its module edited).
function refresh(l) {
  pictures.delete(l.module);
  Object.assign(l, picture(l.module) || { w: 0, h: 0, x0: 0, y0: 0, blocks: 0, canvas: null, owner: new Uint16Array(0) });
  l.list = null;
  // (Other layers drawing the same module.)
  for (const o of layers) if (o !== l && o.module === l.module) { Object.assign(o, pictures.get(l.module)); o.list = null; }
}

// Block `block` of the picked layer set to `f` (its fields changed): kept
// inside its module, the blocks re-sorted, the picture made again.
function setBlock(f) {
  const b = blocksOf(sel)[block];
  const n = { ...b, ...f };
  // (Inside the module, or no further out than it was.)
  n.x = Math.max(Math.min(0, b.x), Math.min(n.x, Math.max(sel.mw - b.w, b.x)));
  n.y = Math.max(Math.min(0, b.y), Math.min(n.y, Math.max(sel.mh - b.h, b.y)));
  n.z = Math.max(0, Math.min(255, n.z));
  const i = level_set_block(sel.module, block, n.x, n.y, n.z, n.fx, n.fy);
  if (i < 0) return;
  block = i;
  refresh(sel);
  draw();
}
// A whole edit from a key: begun, set, kept.
function editKey(f) {
  if (!sel || block < 0) return;
  level_edit_begin(sel.module);
  const b = blocksOf(sel)[block];
  setBlock(typeof f === 'function' ? f(b) : f);
  listLayers();
  edits('');
}

function blocksOf(l) {
  if (!l.list) l.list = JSON.parse(level_blocks(l.module));
  return l.list;
}
function pickAt(l, x, y) {
  sel = l;
  block = l.owner[y * l.w + x] - 1;
  listLayers();
  draw();
}
function step(d) {
  if (!sel) return;
  const n = blocksOf(sel).length;
  if (!n) return;
  block = ((block < 0 ? (d > 0 ? -1 : 0) : block) + d + n) % n;
  listLayers();
  draw();
}
function showBlock() {
  const box = $('block');
  if (!sel) { box.innerHTML = '<div class="note">Click the scene to pick a block.</div>'; return; }
  const list = blocksOf(sel);
  const nav = `<div class="nav"><button id="prev" title="[">◀</button><span>${block < 0 ? 'none' : `${block + 1} of ${list.length}`}</span><button id="next" title="]">▶</button></div>`;
  if (block < 0) {
    box.innerHTML = `${nav}<div class="note">Layer ${sel.slot}: ${list.length} blocks. Click one, or step through them.</div>`;
  } else {
    const b = list[block];
    const row = (k, v) => `<tr><td>${k}</td><td>${v}</td></tr>`;
    box.innerHTML = nav + '<table class="fields">' +
      row('place', `${b.x}, ${b.y}`) + row('size', `${b.w} × ${b.h}`) + row('depth', b.z) +
      row('flips', [b.fx && 'x', b.fy && 'y'].filter(Boolean).join(' ') || 'none') +
      row('image', `#${b.image} (gfx ${b.gfx})`) + row('palette', `#${b.palette} (${b.colours})`) +
      row('in ROM', b.address) + (b.drawn ? '' : row('', 'draws nothing')) + '</table>' +
      '<div class="note">Drag it, or <kbd>←↑→↓</kbd> (<kbd>Shift</kbd>: 8). <kbd>X</kbd> <kbd>Y</kbd> flip, <kbd>+</kbd> <kbd>-</kbd> depth, <kbd>Ctrl</kbd>+<kbd>Z</kbd> undo.</div>';
  }
  $('prev').onclick = () => step(-1);
  $('next').onclick = () => step(1);
}
addEventListener('keydown', (e) => {
  if (e.target.tagName === 'INPUT' || e.target.tagName === 'SELECT' || $('app').hidden) return;
  const by = e.shiftKey ? 8 : 1;
  const moves = { ArrowLeft: [-by, 0], ArrowRight: [by, 0], ArrowUp: [0, -by], ArrowDown: [0, by] };
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') { e.preventDefault(); undo(); return; }
  if (e.ctrlKey || e.metaKey || e.altKey) return;
  if (e.key === ']') step(1);
  else if (e.key === '[') step(-1);
  else if (e.key === 'Escape') { block = -1; listLayers(); draw(); }
  else if (moves[e.key] && sel && block >= 0) { e.preventDefault(); const [dx, dy] = moves[e.key]; editKey((b) => ({ x: b.x + dx, y: b.y + dy })); }
  else if (e.key.toLowerCase() === 'x') editKey((b) => ({ fx: !b.fx }));
  else if (e.key.toLowerCase() === 'y') editKey((b) => ({ fy: !b.fy }));
  else if (e.key === '+' || e.key === '=') editKey((b) => ({ z: b.z + 1 }));
  else if (e.key === '-') editKey((b) => ({ z: b.z - 1 }));
});
// The picked block's outline in layer `l`'s picture placed at (px, py).
function outline(g, l, px, py, s = 1) {
  if (l !== sel || block < 0) return;
  const d = blocksOf(l)[block].drawn;
  if (!d) return;
  const [x, y, w, h] = [px + (d[0] - l.x0) * s, py + (d[1] - l.y0) * s, d[2] * s, d[3] * s];
  g.lineWidth = 1;
  g.strokeStyle = '#000';
  g.strokeRect(x - 0.5, y - 0.5, w + 1, h + 1);
  g.strokeStyle = '#ffd25a';
  g.setLineDash([4, 3]);
  g.strokeRect(x + 0.5, y + 0.5, w - 1, h - 1);
  g.setLineDash([]);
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
    if (l === sel && block < 0) {
      g.strokeStyle = '#d9a441';
      g.lineWidth = 1;
      g.strokeRect(p.x + 0.5, p.y + 0.5, l.w - 1, l.h - 1);
    }
  }
  // (Over everything: a block behind others is still seen where it is.)
  if (sel && !sel.hidden && sel.canvas) {
    const p = placeOf(sel, vw, vh);
    outline(g, sel, p.x, p.y);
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
    const g = c.getContext('2d');
    g.drawImage(l.canvas, 0, 0);
    outline(g, l, 0, 0);
    c.style.width = `${l.w * z}px`;
    c.style.height = `${l.h * z}px`;
    const at = (e) => {
      const r = c.getBoundingClientRect();
      return [Math.floor((e.clientX - r.left) / r.width * l.w), Math.floor((e.clientY - r.top) / r.height * l.h)];
    };
    c.onmousemove = (e) => { const [x, y] = at(e); info(l, x, y); };
    c.onclick = (e) => { const [x, y] = at(e); const top = wrap.scrollTop; pickAt(l, x, y); $('stage-wrap').scrollTop = top; };
    d.appendChild(c);
    wrap.appendChild(d);
  }
}

function info(l, x, y) {
  const k = l.owner[y * l.w + x];
  $('info').textContent = `layer ${l.slot}  module ${l.module}  column ${x + l.x0}  row ${y + l.y0}` + (k ? `  block ${k}` : '');
}

// The topmost layer drawn at canvas pixel (px, py) and the pixel in it.
function hit(c, px, py) {
  for (const l of [...layers].sort((a, b) => a.slot - b.slot)) {
    if (l.hidden || !l.canvas) continue;
    const p = placeOf(l, c.width, c.height);
    const x = px - p.x, y = py - p.y;
    if (x >= 0 && y >= 0 && x < l.w && y < l.h && l.owner[y * l.w + x]) return [l, x, y];
  }
  return null;
}

// Drag to scroll, click to pick a block; the layer under the pointer in
// the info line.
function hookScene(c) {
  let drag = null;
  c.addEventListener('pointerdown', (e) => {
    drag = { x: e.clientX, y: e.clientY, sx: +$('sx').value, sy: +$('sy').value, moved: false };
    // (On the picked block: it moves, not the scene.)
    const r = c.getBoundingClientRect();
    const k = c.width / r.width;
    const h = hit(c, Math.floor((e.clientX - r.left) * k), Math.floor((e.clientY - r.top) * k));
    if (h && h[0] === sel && block >= 0 && sel.owner[h[2] * sel.w + h[1]] === block + 1) {
      const b = blocksOf(sel)[block];
      drag.block = { x: b.x, y: b.y, k, begun: false };
    }
    c.setPointerCapture(e.pointerId);
    c.classList.add('drag');
  });
  c.addEventListener('pointerup', (e) => {
    const d = drag;
    drag = null;
    c.classList.remove('drag');
    if (d && d.block && d.block.begun) { listLayers(); edits(''); return; }
    if (!d || d.moved) return;
    const r = c.getBoundingClientRect();
    const k = c.width / r.width;
    const h = hit(c, Math.floor((e.clientX - r.left) * k), Math.floor((e.clientY - r.top) * k));
    if (h) pickAt(...h);
    else { block = -1; listLayers(); draw(); }
  });
  c.addEventListener('pointermove', (e) => {
    const r = c.getBoundingClientRect();
    const k = c.width / r.width;
    if (drag && !drag.moved && Math.hypot(e.clientX - drag.x, e.clientY - drag.y) > 4) drag.moved = true;
    if (drag && drag.moved && drag.block) {
      const d = drag.block;
      if (!d.begun) { level_edit_begin(sel.module); d.begun = true; }
      const x = d.x + Math.round((e.clientX - drag.x) * d.k), y = d.y + Math.round((e.clientY - drag.y) * d.k);
      const b = blocksOf(sel)[block];
      if (!d.queued && (b.x !== x || b.y !== y)) {
        d.queued = true;
        requestAnimationFrame(() => { d.queued = false; if (drag && drag.block === d) setBlock({ x, y }); });
      }
      return;
    }
    if (drag && drag.moved) {
      const ext = extent();
      const vw = screenW || ext.w;
      // (Dragged by the front layer's speed: the widest.)
      const span = Math.max(1, ext.w - vw), spanY = Math.max(1, ext.h - SCREEN_H);
      $('sx').value = Math.max(0, Math.min(1000, drag.sx - (e.clientX - drag.x) * k / span * 1000));
      $('sy').value = Math.max(0, Math.min(1000, drag.sy - (e.clientY - drag.y) * k / spanY * 1000));
      draw();
      return;
    }
    if (drag) return;
    const h = hit(c, Math.floor((e.clientX - r.left) * k), Math.floor((e.clientY - r.top) * k));
    if (h) info(...h);
    else $('info').textContent = '';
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
