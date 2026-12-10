// The level viewer: the stages' background layers, each module drawn
// whole by the wasm (level_open / level_picture) from the player's own ROM
// set, read here and never uploaded. The game's page keeps a remembered
// ROM set's handle in IndexedDB; it is offered here too.
import init, { level_open, level_picture, level_blocks, level_edit_begin, level_set_block, level_undo, level_patch, level_load_patch, level_stage, level_custom_new, level_copy_block, level_remove_block, level_set_image, level_clip_block, level_paste_block, level_replace_layer } from './umk3.js';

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

// ---- custom levels. The real stages are only looked at (and their
// blocks picked, for checking); a custom level is a stage's copy (its
// modules copied into the ROM's free space by the wasm), edited, kept in
// this browser as patch text with its name and the stage it plays in
// place of, saved to and loaded from a file.
const CUSTOM_KEY = 'umk3-custom-levels';
let customs = (() => { try { return JSON.parse(localStorage.getItem(CUSTOM_KEY)) || []; } catch { return []; } })();
let current = null; // the custom level open, or null (a real stage)
const editable = () => current !== null;
function keepCustoms() {
  try { localStorage.setItem(CUSTOM_KEY, JSON.stringify(customs)); } catch (e) { note(`Not kept in this browser: ${e}`); }
}
function note(t) { $('edit-note').textContent = t; }
function patchOf(c) {
  return `# level: ${c.name.replace(/\n/g, ' ')}\n# base: ${hex2(c.base)}\n` + level_patch();
}
// After an edit: the level kept.
function edits(t) {
  if (!current) return;
  current.patch = patchOf(current);
  keepCustoms();
  if (t !== undefined) note(t);
}
// The open custom level's stage read again (a layer's module may have
// changed): the layers' eyes and the picked layer kept, by slot.
function reloadStage() {
  pictures.clear();
  const was = new Map(layers.map((l) => [l.slot, l]));
  const picked = sel && sel.slot;
  if (current) stage = JSON.parse(level_stage(current.base) || 'null') || stage;
  layers = stage.layers.map((l) => ({ ...l, ...(picture(l.module) || { w: 0, h: 0, x0: 0, y0: 0, blocks: 0, canvas: null }), hidden: !!(was.get(l.slot) || {}).hidden }));
  sel = layers.find((l) => l.slot === picked) || null;
  listLayers();
  draw();
}
$('undo').onclick = () => undo();
function undo() {
  if (!editable()) return;
  if (!level_undo()) return note('Nothing to undo.');
  block = -1;
  reloadStage();
  edits('');
}
function download(name, text) {
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([text], { type: 'text/plain' }));
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}
$('save').onclick = () => current && download(`${current.name.replace(/[^\w -]+/g, '_') || 'level'}.umk3level.txt`, current.patch);
$('new').onclick = () => {
  if (current || !stage) return;
  const name = prompt('Name for your level:', `My ${stage.name || `stage ${hex2(stage.id)}`}`);
  if (!name) return;
  try {
    level_custom_new(stage.id);
    const c = { key: `${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}`, name, base: stage.id, patch: '' };
    current = c;
    c.patch = patchOf(c);
    customs.push(c);
    keepCustoms();
    showStages(`c:${c.key}`);
    note(`Made "${name}" from ${stage.name}. It plays in place of that stage.`);
  } catch (err) { note(`Not made: ${err}`); }
};
$('load').onchange = async () => {
  const f = $('load').files[0];
  $('load').value = '';
  if (!f) return;
  const text = await f.text();
  const base = parseInt((text.match(/^# base: ([0-9a-f]+)/im) || [])[1], 16);
  const name = (text.match(/^# level: (.*)$/m) || [])[1] || f.name.replace(/\.umk3level\.txt$|\.txt$/, '');
  if (!stages.some((s) => s.id === base)) return note(`${f.name} is not a level file (no "# base:" line naming its stage).`);
  try {
    level_load_patch(text);
    const c = { key: `${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}`, name, base, patch: text };
    customs.push(c);
    keepCustoms();
    showStages(`c:${c.key}`);
    note(`Loaded "${name}".`);
  } catch (err) { note(`${f.name} did not load: ${err}`); }
};
$('rename').onclick = () => {
  if (!current) return;
  const name = prompt('New name:', current.name);
  if (!name) return;
  current.name = name;
  edits('');
  showStages(`c:${current.key}`);
};
$('delete').onclick = () => {
  if (!current || !confirm(`Delete "${current.name}"? (Save it to a file first to keep it.)`)) return;
  customs = customs.filter((c) => c !== current);
  keepCustoms();
  const base = current.base;
  current = null;
  showStages(`r:${base}`);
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

// The stage list: the real stages (looked at only), then the custom
// levels. Values r:ID and c:KEY.
function showStages(want) {
  const s = $('stages');
  s.innerHTML = '';
  const group = (label) => { const g = document.createElement('optgroup'); g.label = label; s.appendChild(g); return g; };
  const real = group('Stages (look only)');
  for (const st of stages) real.appendChild(new Option(`${hex2(st.id)}  ${st.name || '(unnamed)'}`, `r:${st.id}`));
  if (customs.length) {
    const mine = group('My levels');
    for (const c of customs) mine.appendChild(new Option(`${c.name}  (${(stages.find((x) => x.id === c.base) || {}).name || hex2(c.base)})`, `c:${c.key}`));
  }
  if (!want) {
    const h = location.hash.match(/(stage|level)=([\w]+)/i);
    want = h ? (h[1] === 'stage' ? `r:${parseInt(h[2], 16)}` : `c:${h[2]}`) : '';
  }
  s.value = [...s.options].some((o) => o.value === want) ? want : `r:${stages[0].id}`;
  s.onchange = () => pick(s.value);
  pick(s.value);
}

function pick(v) {
  const [kind, k] = [v.slice(0, 1), v.slice(2)];
  pictures.clear();
  if (kind === 'c') {
    current = customs.find((c) => c.key === k);
    try { level_load_patch(current.patch); } catch (err) { note(`"${current.name}" did not load: ${err}`); }
    stage = JSON.parse(level_stage(current.base) || 'null') || stages.find((x) => x.id === current.base);
    history.replaceState(null, '', `#level=${current.key}`);
  } else {
    current = null;
    stage = stages.find((x) => x.id === +k);
    history.replaceState(null, '', `#stage=${hex2(stage.id)}`);
  }
  $('edit-real').hidden = editable();
  $('edit-mine').hidden = !editable();
  if (current) $('level-name').textContent = current.name;
  layers = stage.layers.map((l) => ({ ...l, ...(picture(l.module) || { w: 0, h: 0, x0: 0, y0: 0, blocks: 0, canvas: null }), hidden: false }));
  sel = null;
  block = -1;
  $('sx').value = stage.wr > stage.wl && stage.wratio > 0 ? Math.round((stage.camera - stage.wl) / (stage.wr - stage.wl) * 1000) : 500;
  const [ya, yb] = yRange();
  $('sy').value = yb > ya ? Math.round(((stage.cy || 0) - ya) / (yb - ya) * 1000) : 0;
  listLayers();
  draw();
}

// ---- the clipboard: a block or a layer copied from any stage (the real
// ones too), pasted into a custom level: a block added to the picked
// layer (with its picture's and colours' entries), a layer's blocks in
// place of the picked layer's. Kept while the page is open.
let clip = null; // {kind: 'block', hex, w, h, x, y, canvas, from} or {kind: 'layer', module, from, level}
const here = () => `${current ? `"${current.name}"` : stage.name || `stage ${hex2(stage.id)}`}`;
function copyBlockToClip() {
  if (!sel || block < 0) return;
  const hex = level_clip_block(sel.module, block);
  if (!hex) return;
  const b = blocksOf(sel)[block];
  // (Its picture: the pixels it draws in its layer, others' left out.)
  let canvas = null;
  if (b.drawn && sel.canvas) {
    const [dx, dy, dw, dh] = b.drawn;
    const [ox, oy] = [dx - sel.x0, dy - sel.y0];
    canvas = document.createElement('canvas');
    canvas.width = dw;
    canvas.height = dh;
    const g = canvas.getContext('2d');
    g.drawImage(sel.canvas, -ox, -oy);
    const img = g.getImageData(0, 0, dw, dh);
    for (let y = 0; y < dh; y++) for (let x = 0; x < dw; x++) {
      const sx = ox + x, sy = oy + y;
      if (sx < 0 || sy < 0 || sx >= sel.w || sy >= sel.h || sel.owner[sy * sel.w + sx] !== block + 1) img.data[(y * dw + x) * 4 + 3] = 0;
    }
    g.putImageData(img, 0, 0);
  }
  clip = { kind: 'block', hex, w: b.w, h: b.h, x: b.x, y: b.y, canvas, from: `${here()}, layer ${sel.slot}, block ${block + 1}` };
  showClip();
  note('Block copied.');
}
function copyLayerToClip() {
  if (!sel) return;
  clip = { kind: 'layer', module: sel.module, level: current && current.key, canvas: sel.canvas, w: sel.w, h: sel.h, from: `${here()}, layer ${sel.slot} (${sel.blocks} blocks)` };
  showClip();
  note('Layer copied.');
}
// Where a pasted block goes: the middle of the screen (in the scene view;
// else where it was), inside the module.
function pastePlace(l) {
  let x = clip.x, y = clip.y;
  const c = $('scene');
  if (view === 'scene' && c) {
    const p = placeOf(l, c.width, c.height);
    x = Math.round(c.width / 2 - p.x + l.x0 - clip.w / 2);
    y = Math.round(c.height / 2 - p.y + l.y0 - clip.h / 2);
  }
  return [Math.max(0, Math.min(x, l.mw - clip.w)), Math.max(0, Math.min(y, l.mh - clip.h))];
}
function paste() {
  if (!clip || !editable()) return;
  if (!sel) return note('Pick the layer to paste into first.');
  if (clip.kind === 'layer') return replaceLayer();
  try {
    const [x, y] = pastePlace(sel);
    block = level_paste_block(sel.module, clip.hex, x, y);
    refresh(sel);
    listLayers();
    draw();
    edits(`Pasted into layer ${sel.slot} at ${x}, ${y}: drag it into place.`);
  } catch (err) { edits(`Not pasted: ${err && err.message ? err.message : err}`); }
}
// (A custom level's modules: in the program ROM's free stretch, bytes
// BE900h-CF000h, as level.rs keeps them.)
const isCustomModule = (m) => { const a = parseInt(m, 16); return a >= 0xFFDF4800 && a < 0xFFE78000; };
function replaceLayer() {
  if (!clip || clip.kind !== 'layer' || !editable() || !sel) return;
  // (A custom level's own modules are only in its own patch.)
  if (isCustomModule(clip.module) && clip.level !== current.key) return note('That layer is another of your levels\' own: copy it from a real stage instead.');
  if (!confirm(`Replace layer ${sel.slot}'s blocks with ${clip.from}?`)) return;
  try {
    level_replace_layer(sel.module, clip.module);
    block = -1;
    reloadStage();
    edits(`Layer ${sel ? sel.slot : ''} now shows ${clip.from}.`);
  } catch (err) { edits(`Not replaced: ${err && err.message ? err.message : err}`); }
}
function showClip() {
  const box = $('clip');
  if (!clip) { box.innerHTML = '<div class="note">Empty. Pick a block (or a layer) in any stage and copy it: <kbd>Ctrl</kbd>+<kbd>C</kbd>.</div>'; return; }
  const what = clip.kind === 'block' ? `A block, ${clip.w}×${clip.h}` : `A layer, ${clip.w}×${clip.h}`;
  const can = editable() && sel;
  const act = clip.kind === 'block' ? `Paste into layer ${sel ? sel.slot : ''}` : `Replace layer ${sel ? sel.slot : ''} with it`;
  box.innerHTML = `<div class="clip-pic"></div><div class="note">${what}, from ${clip.from}.</div>` +
    (editable() ? `<div class="edits"><button id="paste" style="grid-column: 1 / 3" ${can ? '' : 'disabled'} title="Ctrl+V">${can ? act : 'Pick a layer to paste into'}</button></div>` : '<div class="note">Open one of your levels to paste it.</div>');
  if (clip.canvas) {
    const c = document.createElement('canvas');
    // (Up to 3× when small, down to the panel's width when not.)
    const s = Math.min(3, 226 / clip.canvas.width, 120 / clip.canvas.height);
    c.width = clip.canvas.width;
    c.height = clip.canvas.height;
    c.getContext('2d').drawImage(clip.canvas, 0, 0);
    c.style.width = `${Math.max(1, Math.round(c.width * s))}px`;
    box.querySelector('.clip-pic').appendChild(c);
  }
  if (editable() && can) $('paste').onclick = paste;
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
  showClip();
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
// Copy, delete, image: each a whole edit (the wasm keeps its undo step).
function tryEdit(f) {
  if (!editable() || !sel || block < 0) return;
  try {
    const r = f();
    if (typeof r === 'number') block = r;
    refresh(sel);
    if (block >= blocksOf(sel).length) block = blocksOf(sel).length - 1;
    listLayers();
    draw();
    edits('');
  } catch (err) { edits(String(err && err.message ? err.message : err)); }
}
const duplicateBlock = () => tryEdit(() => level_copy_block(sel.module, block));
const removeBlock = () => tryEdit(() => { level_remove_block(sel.module, block); block = -1; });
const setImage = (image, palette) => tryEdit(() => level_set_image(sel.module, block, image, palette));

// A whole edit from a key: begun, set, kept.
function editKey(f) {
  if (!editable() || !sel || block < 0) return;
  level_edit_begin(sel.module);
  const b = blocksOf(sel)[block];
  setBlock(typeof f === 'function' ? f(b) : f);
  listLayers();
  edits('');
}

// The image and palette pairs the module's blocks use, as options.
function images(list, b) {
  const seen = new Map();
  for (const x of list) {
    const k = `${x.image},${x.palette}`;
    if (!seen.has(k)) seen.set(k, `image #${x.image}, palette #${x.palette}, ${x.w}×${x.h}`);
  }
  const cur = `${b.image},${b.palette}`;
  return [...seen].sort((a, c) => a[0].localeCompare(c[0], undefined, { numeric: true }))
    .map(([k, t]) => `<option value="${k}"${k === cur ? ' selected' : ''}>${t}</option>`).join('');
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
    box.innerHTML = `${nav}<div class="note">Layer ${sel.slot}: ${list.length} blocks. Click one, or step through them.</div>` +
      '<div class="edits"><button id="copy-layer" style="grid-column: 1 / 3">Copy this layer</button></div>';
    $('copy-layer').onclick = copyLayerToClip;
  } else {
    const b = list[block];
    const row = (k, v) => `<tr><td>${k}</td><td>${v}</td></tr>`;
    box.innerHTML = nav + '<table class="fields">' +
      row('place', `${b.x}, ${b.y}`) + row('size', `${b.w} × ${b.h}`) + row('depth', b.z) +
      row('flips', [b.fx && 'x', b.fy && 'y'].filter(Boolean).join(' ') || 'none') +
      row('image', `#${b.image} (gfx ${b.gfx})`) + row('palette', `#${b.palette} (${b.colours})`) +
      row('in ROM', b.address) + (b.drawn ? '' : row('', 'draws nothing')) + '</table>' +
      '<div class="edits"><button id="copy" title="Ctrl+C" style="grid-column: 1 / 3">Copy to the clipboard</button></div>' +
      (!editable() ? '<div class="note">A real stage: looked at only. Copy its blocks into your own level, or make your own level from it (below).</div>' : (`<div class="edits"><button id="duplicate" title="D">Duplicate</button><button id="remove" title="Delete">Delete</button></div>` +
      `<label style="margin:8px 0 2px">Image (the ones this module's blocks use)</label><select id="image" style="width:100%">${images(list, b)}</select>` +
      '<div class="note">Drag it, or <kbd>←↑→↓</kbd> (<kbd>Shift</kbd>: 8). <kbd>X</kbd> <kbd>Y</kbd> flip, <kbd>+</kbd> <kbd>-</kbd> depth, <kbd>D</kbd> duplicate, <kbd>Del</kbd> delete, <kbd>Ctrl</kbd>+<kbd>Z</kbd> undo.</div>'));
  }
  $('prev').onclick = () => step(-1);
  $('next').onclick = () => step(1);
  if (block >= 0) $('copy').onclick = copyBlockToClip;
  if (block >= 0 && editable()) {
    $('duplicate').onclick = duplicateBlock;
    $('remove').onclick = removeBlock;
    $('image').onchange = () => { const [i, p] = $('image').value.split(',').map(Number); setImage(i, p); };
  }
}
addEventListener('keydown', (e) => {
  if (e.target.tagName === 'INPUT' || e.target.tagName === 'SELECT' || $('app').hidden) return;
  const by = e.shiftKey ? 8 : 1;
  const moves = { ArrowLeft: [-by, 0], ArrowRight: [by, 0], ArrowUp: [0, -by], ArrowDown: [0, by] };
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') { e.preventDefault(); undo(); return; }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'c' && sel) { e.preventDefault(); if (block >= 0) copyBlockToClip(); else copyLayerToClip(); return; }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'v' && clip) { e.preventDefault(); paste(); return; }
  if (e.ctrlKey || e.metaKey || e.altKey) return;
  if (e.key === ']') step(1);
  else if (e.key === '[') step(-1);
  else if (e.key === 'Escape') { block = -1; listLayers(); draw(); }
  else if (moves[e.key] && sel && block >= 0) { e.preventDefault(); const [dx, dy] = moves[e.key]; editKey((b) => ({ x: b.x + dx, y: b.y + dy })); }
  else if ((e.key === 'Delete' || e.key === 'Backspace') && sel && block >= 0) { e.preventDefault(); removeBlock(); }
  else if (e.key.toLowerCase() === 'd' && sel && block >= 0) duplicateBlock();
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
// In a screen view of a fight stage, as the game scrolls them: the
// camera between the world's ends (the slider), each layer's scroll its
// start plus the camera's move times its ratio over the fighters' plane's;
// a module column x is at x - that from the 4:3 picture's left edge.
function camera() {
  return stage.wl + (stage.wr - stage.wl) * (+$('sx').value / 1000);
}
const scrolls = () => view === 'scene' && screenW > 0 && stage && stage.wratio > 0 && stage.wr > stage.wl;
// The camera's y: one scroll for every layer (a row is drawn at row - y),
// the slider over every row a layer has; at rest where the stage starts.
function yRange() {
  let top = stage.cy || 0, bottom = stage.cy || 0;
  for (const l of layers) {
    if (!l.canvas) continue;
    top = Math.min(top, l.y + l.y0);
    bottom = Math.max(bottom, l.y + l.y0 + l.h - SCREEN_H);
  }
  return [top, bottom];
}
function cameraY() {
  const [a, b] = yRange();
  return Math.round(a + (b - a) * (+$('sy').value / 1000));
}
function placeOf(l, vw, vh) {
  const tx = +$('sx').value / 1000, ty = +$('sy').value / 1000;
  if (scrolls()) {
    const lx = l.scroll + (camera() - stage.camera) * l.ratio / stage.wratio;
    return { x: Math.round(l.x + l.x0 - lx + (vw - 400) / 2), y: l.y + l.y0 - cameraY() };
  }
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
  const [ya, yb] = yRange();
  $('sy-grp').hidden = whole || (scrolls() ? yb - ya < 8 : ext.h <= SCREEN_H + 64);
  $('cam').textContent = scrolls() ? `camera ${Math.round(camera())}, ${cameraY()}` : '';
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
    if (editable() && h && h[0] === sel && block >= 0 && sel.owner[h[2] * sel.w + h[1]] === block + 1) {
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
      // (Dragged with the fighters' plane: the camera's own move; else by
      // the widest layer.)
      const span = scrolls() ? (stage.wr - stage.wl) : Math.max(1, ext.w - vw);
      const spanY = Math.max(1, scrolls() ? yRange()[1] - yRange()[0] : ext.h - SCREEN_H);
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
