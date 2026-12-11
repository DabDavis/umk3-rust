// F3: a bug report or a feature request, from the game or its first page. A
// dialog sends the note, a picture of the screen, the game's state and the
// console's last lines to the report server (server/reports.js, at
// reports/ beside the page), whose public board shows the note, the name
// and the picture, never the rest. Nothing goes unless Send is pressed.
//
// Loaded before the game's modules: its keys come first, and it works when
// they do not. main.js gives it the game's part ([`game`]).

const $ = (id) => document.getElementById(id);
const BUILD = (import.meta.url.match(/\/v\/([0-9a-f]+)\//) || [])[1] || 'dev';
const query = new URLSearchParams(location.search);
// (?reports=URL: another server, for checks.)
const SERVER = (query.get('reports') || new URL('reports', location.href.replace(/[^/]*([?#].*)?$/, '')).href).replace(/\/+$/, '');
const NAME_KEY = 'umk3-name';

// ---- the console's last lines
const opened = Date.now();
const log = [];
function note(level, args) {
  const t = args.map((a) => (a instanceof Error ? a.stack || String(a) : String(a))).join(' ').slice(0, 400);
  log.push(`[${((Date.now() - opened) / 1000).toFixed(1)}] ${level} ${t}`);
  if (log.length > 100) log.shift();
}
for (const level of ['log', 'info', 'warn', 'error']) {
  const to = console[level].bind(console);
  console[level] = (...a) => { try { note(level, a); } catch { /* never in its way */ } to(...a); };
}
addEventListener('error', (e) => note('error', [e.message || 'a file did not load']));
addEventListener('unhandledrejection', (e) => note('error', [`unhandled: ${e.reason}`]));

// ---- the dialog
let up = false;
let shot = '';
/// What main.js gives: running() whether there is a game, state() its
/// state as text, pause(on).
let game = { running: () => false, state: () => '', pause: () => {} };
export const useGame = (g) => { game = g; };
export const reporting = () => up;

// The screen, as the game draws its next frame (the canvas holds it until
// the browser has shown it, and the game's own callback comes first).
function picture() {
  return new Promise((done) => {
    if (!game.running()) return done('');
    const late = setTimeout(() => done(''), 1000);
    requestAnimationFrame(() => {
      try {
        const src = $('umk3');
        const k = Math.min(1, 960 / src.width);
        const to = document.createElement('canvas');
        to.width = Math.round(src.width * k);
        to.height = Math.round(src.height * k);
        to.getContext('2d').drawImage(src, 0, 0, to.width, to.height);
        done(to.toDataURL('image/jpeg', 0.8));
      } catch (e) { console.warn(`no picture: ${e}`); done(''); }
      clearTimeout(late);
    });
  });
}
const kind = () => document.querySelector('input[name=rp-kind]:checked').value;
function kindChanged() {
  const bug = kind() === 'bug';
  $('rp-note').placeholder = bug ? 'What happened, and what you were doing' : 'What you would like';
  $('rp-shot-row').hidden = !shot;
  $('rp-pic').hidden = !shot || !$('rp-shot').checked;
}
export async function openReport(text = '') {
  if (up) return;
  up = true;
  shot = await picture();
  try { game.pause(true); } catch { /* it has stopped */ }
  $('rp-note').value = text;
  $('rp-line').textContent = '';
  $('rp-send').disabled = false;
  document.querySelector('input[name=rp-kind][value=bug]').checked = true;
  $('rp-shot').checked = true;
  if (shot) $('rp-pic').src = shot;
  try { $('rp-name').value = localStorage.getItem(NAME_KEY) || ''; } catch { /* none kept */ }
  kindChanged();
  $('report').hidden = false;
  $('rp-note').focus();
}
function close() {
  up = false;
  $('report').hidden = true;
  try { game.pause(false); } catch { /* it has stopped */ }
  if (game.running() && $('net').hidden) $('umk3').focus();
}
function line(t, bad) { $('rp-line').textContent = t; $('rp-line').classList.toggle('bad', !!bad); }
function platform() {
  const ua = navigator.userAgent;
  const os = (ua.match(/Windows|Android|iPhone|iPad|CrOS|Mac OS X|Linux/) || ['other'])[0];
  const b = ua.match(/(Edg|OPR|Firefox|Chrome|Version)\/(\d+)/);
  return `${os} ${b ? `${b[1]} ${b[2]}` : ''}`.trim();
}
async function send() {
  const text = $('rp-note').value.trim();
  if (!text) { $('rp-note').focus(); return line('Say what it is first.', true); }
  $('rp-send').disabled = true;
  line('Sending…');
  let state = '';
  try { state = game.state(); } catch (e) { state = `(the game's state could not be read: ${e})`; }
  state += `page ${((Date.now() - opened) / 1000).toFixed(0)} s, window ${innerWidth}x${innerHeight} at ${devicePixelRatio}`;
  if (query.get('report')) state += `, from ${query.get('report')}`;
  try {
    const r = await fetch(`${SERVER}/send`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ kind: kind(), note: text, name: $('rp-name').value.trim(), shot: $('rp-shot').checked ? shot : '', build: BUILD, platform: platform(), state, log: log.join('\n') }),
    });
    const j = await r.json().catch(() => ({}));
    if (!r.ok || !j.id) throw new Error(j.error || `The report server answered ${r.status}.`);
    $('rp-note').value = '';
    line('Sent. Thank you.');
    setTimeout(() => { if (up) close(); }, 1500);
  } catch (e) {
    $('rp-send').disabled = false;
    line(e instanceof TypeError ? 'The report server cannot be reached.' : e.message, true);
  }
}

// (Window, capturing: before the game's and the lobby's own.)
for (const ev of ['keydown', 'keyup']) {
  addEventListener(ev, (e) => {
    if (!up && e.code !== 'F3') return;
    e.stopImmediatePropagation();
    if (e.code === 'F3') e.preventDefault();
    if (ev !== 'keydown' || e.repeat) return;
    if (!up) openReport();
    else if (e.code === 'Escape' || e.code === 'F3') close();
  }, true);
}
for (const r of document.querySelectorAll('input[name=rp-kind]')) r.onchange = kindChanged;
$('rp-shot').onchange = kindChanged;
$('rp-form').onsubmit = (e) => { e.preventDefault(); send(); };
$('rp-close').onclick = close;
$('rp-board').href = `${SERVER}/`;
for (const b of document.querySelectorAll('.report-open')) b.onclick = () => openReport();
// (The window version's F3 opens the page so.)
if (query.has('report')) openReport();
