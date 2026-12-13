// Online play's page side: the line to the lobby's server and the line to
// the other player. The lobby itself is the wasm's (app/src/lobby), drawn
// as the game's own; so is the game (app/src/net.rs: both sides' frames,
// rollback), which is handed each packet and gives its own to
// umk3Page.netSend. Two players' packets go straight to each other (a
// WebRTC data channel) once that works, through the server until then, or
// if it never does.
import { frames, net_id, net_start, net_receive, net_end, net_finish, net_stats, lobby_open, lobby_is_open, lobby_connected, lobby_message, lobby_say, lobby_point, news, news_own } from './umk3.js';

const $ = (id) => document.getElementById(id);
// (?net=URL: another server, for checks; ?relay: never directly.)
const query = new URLSearchParams(location.search);
const SERVER = query.get('net') || `${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}${location.pathname.replace(/[^/]*$/, '')}ws`;
const RTC = { iceServers: [{ urls: 'stun:stun.l.google.com:19302' }] };
const LOST_MS = 12000;
const TAPE = 0x57;   // a packet for those who watch (app/src/net.rs)

let ws = null;       // the server
const peers = new Map(); // the other players, directly: {pc, dc, sigs, early} by place
let match = null;    // {name, side, n, mate, watching, heard, timer, told, over}
let running = false; // the game can be called

// ---------------------------------------------------------------- the server
function say(m) { if (ws && ws.readyState === 1) ws.send(JSON.stringify(m)); }
function connect() {
  if (ws && ws.readyState <= 1) return;
  const w = ws = new WebSocket(SERVER);
  w.binaryType = 'arraybuffer';
  w.onopen = () => { if (ws === w) lobby_connected(true); };
  w.onclose = () => {
    if (ws !== w) return;
    ws = null;
    lobby_connected(false);
    // (A match that goes straight to the other player goes on.)
    if (match && !match.over && !direct()) end('The connection was lost.');
    if (lobby_is_open()) {
      lobby_say('The online server cannot be reached.', true);
      setTimeout(() => { if (!ws && lobby_is_open()) connect(); }, 3000);
    }
  };
  w.onmessage = (e) => {
    if (typeof e.data !== 'string') return got(new Uint8Array(e.data));
    const m = JSON.parse(e.data);
    switch (m.t) {
      case 'start': return begin(m);
      case 'watch': return begin({ ...m, side: 0, watching: true, name: m.names.join(' vs ') });
      case 'sig': return signal(m.from ?? 1 - match?.side, m.d);
      case 'pong': lastMs = Math.round(performance.now() - m.at); return;
      case 'gone':
        if (match && !match.over && direct()) { match.told = true; return; }
        if (match && !match.over) end(m.why);
        return;
      case 'over': return overThere(m);
      case 'chat':
        if (m.notice && match && !match.over) toast(m.lines.map((l) => l.x).join(' '), 8000);
    }
    lobby_message(e.data);
  };
}
let lastMs = -1;
setInterval(() => say({ t: 'ping', at: performance.now(), ms: lastMs }), 4000);

// What the lobby wants (called from inside the game's frame: after it).
export function lobbyDo(json) { queueMicrotask(() => wanted(JSON.parse(json), json)); }
function wanted(m, json) {
  switch (m.do) {
    case undefined: if (ws && ws.readyState === 1) ws.send(json); return;
    case 'hi': return say({ t: 'hi', v: 3, name: m.name, face: m.face, ver: net_id() });
    case 'name': return keep(m.name, m.face);
    case 'invite': return invite(m.code);
    case 'update': return location.reload();
    case 'seen': return seenNews(m.id);
    case 'close': {
      const w = ws;
      ws = null;
      if (w) w.close();
    }
  }
}
const anyone = Math.floor(Math.random() * 22);
function kept() {
  try { return [localStorage.getItem('umk3-name') || '', +(localStorage.getItem('umk3-face') ?? anyone)]; } catch { return ['', anyone]; }
}
function keep(name, face) {
  try { localStorage.setItem('umk3-name', name); localStorage.setItem('umk3-face', face); } catch { /* not kept */ }
}
async function invite(code) {
  const u = new URL(location.href);
  u.search = u.hash = '';
  u.searchParams.set('join', code);
  try { await navigator.clipboard.writeText(u.href); lobby_say('The link is copied: send it to someone.', false); } catch { prompt('The link:', u.href); }
}

// ---------------------------------------------------------------- a match
const open = (p) => !!p.dc && p.dc.readyState === 'open';
const direct = () => peers.size > 0 && [...peers.values()].every(open);
function begin(m) {
  if (match) drop();
  const watching = !!m.watching;
  // (Places with a player: in teams one may be empty, its mate plays both.)
  const here = Array.from({ length: m.n || 2 }, (_, i) => !m.here || m.here[i] !== false);
  match = { name: m.name, side: m.side, n: m.n || 2, here, players: here.filter(Boolean).length, mate: m.mate || '', watching, heard: performance.now(), start: performance.now(), timer: 0, told: false, over: false };
  $('umk3').focus();
  const solo = match.n > 2 && !here[m.side ^ 2];
  toast(watching ? `Watching ${m.name}. Escape leaves.` : solo ? `Your team is you: both fighters on the ${m.side % 2 ? 'right' : 'left'} are yours. Against ${m.name}.` : match.mate ? `${match.mate} and you against ${m.name}. Yours is the ${m.side < 2 ? 'first' : 'second'} fighter on the ${m.side % 2 ? 'right' : 'left'}.` : `Fighting ${m.name}. You are player ${m.side + 1}.`, match.mate ? 10000 : 6000);
  try { net_start(m.side, m.seed, m.mode, watching, here.reduce((b, h, i) => b | (h ? 1 << i : 0), 0)); } catch (e) { return end(`The match did not start: ${e}`); }
  $('net-bar').hidden = false;
  match.timer = setInterval(look, 500);
  if (!watching && !query.has('relay')) for (let i = 0; i < match.n; i++) if (i !== m.side && here[i]) rtc(i);
}
function got(data) {
  if (!match) return;
  match.heard = performance.now();
  // (By who sent it: each must be heard of.)
  if (!match.watching) (match.from ??= {})[data[1]] = match.heard;
  net_receive(data);
}
export function netSend(p) {
  if (!match) return;
  // (A copy: p is in the wasm's memory.)
  if (p[0] === TAPE) { if (ws && ws.readyState === 1) ws.send(p.slice()); return; }
  for (const o of peers.values()) if (open(o) && o.dc.bufferedAmount < 8192) o.dc.send(p.slice());
  // (Somebody cannot be reached so: to all of them.)
  if (!direct() && ws && ws.readyState === 1 && ws.bufferedAmount < 8192) ws.send(p.slice());
}
function look() {
  if (!match || match.over) return;
  let s;
  try { s = JSON.parse(net_stats()); } catch { return; }
  if (match.watching) {
    $('net-info').textContent = s.behind > 90 ? `${match.name} · catching up…` : `watching ${match.name}`;
    return;
  }
  // (The one last heard of longest ago, of those ever heard of.)
  const times = Object.values(match.from || {});
  const quiet = performance.now() - (times.length === match.players - 1 ? Math.min(...times) : match.players > 2 ? match.start : match.heard);
  if (quiet > LOST_MS || (match.told && quiet > 2000)) return end(match.told ? `${match.name} left.` : `Lost touch with ${match.name}.`);
  $('net-info').textContent = quiet > 1500 ? `waiting for ${match.name}…` : `${match.mate && !s.driving ? `${match.mate} has the controls · ` : match.mate ? 'You have the controls · ' : ''}${match.name} · ${Math.round(s.ping)} ms${direct() ? '' : ' (by the server)'}`;
}
// The match is done with, here.
function drop() {
  if (!match) return;
  clearInterval(match.timer);
  match = null;
  for (const p of peers.values()) p.pc.close();
  peers.clear();
  $('net-bar').hidden = true;
  net_end();
}
// It ended without a winner (why: shown).
export function end(why) {
  if (!match) return;
  // (What it was is for the server to know, while it is there.)
  if (match.watching) say({ t: 'watch', on: false });
  else if (!match.over) say({ t: 'result', w: -1 });
  drop();
  openLobby();
  if (why) lobby_say(why, true);
}
// It was fought to its end: the lobby again, and the line kept a little,
// for the other side to get there too.
export function netOver(w) {
  if (!match || match.over) return;
  const m = match;
  m.over = true;
  $('net-bar').hidden = true;
  if (!m.watching) {
    say({ t: 'result', w });
    lobby_say(w < 0 ? 'A draw.' : w === m.side % 2 ? 'You won!' : `${m.name} won.`, false);
  }
  openLobby();
  setTimeout(() => { if (match === m) drop(); }, 1500);
}
// The server says it is over.
function overThere(m) {
  const was = match;
  if (!was || was.over) return;
  if (m.why) return end(m.why);
  if (was.watching) net_finish();
  setTimeout(() => { if (match === was && !was.over) end(''); }, was.watching ? 10000 : 4000);
}
export function leave() {
  if (!match || match.over) return;
  if (match.watching) return end('');
  const sure = confirm('Leave the match?');
  // (Keys let go meanwhile were not heard of: as when the page loses focus.)
  window.dispatchEvent(new Event('blur'));
  if (sure && match) {
    say({ t: 'leave' });
    drop();
    openLobby();
  }
}

// Straight to the other players: to each, the one of the lower place offers.
async function rtc(to) {
  const pc = new RTCPeerConnection(RTC);
  const p = { pc, dc: null, sigs: Promise.resolve(), early: [] };
  peers.set(to, p);
  const here = () => peers.get(to) === p;
  const channel = (c) => {
    c.binaryType = 'arraybuffer';
    c.onopen = () => { if (here()) p.dc = c; };
    c.onmessage = (e) => { if (here() && e.data instanceof ArrayBuffer) got(new Uint8Array(e.data)); };
    c.onclose = () => { if (here() && p.dc === c) { p.dc = null; if (match && !match.over && (match.told || !ws)) end(`${match.name} left.`); } };
  };
  pc.onicecandidate = (e) => { if (e.candidate && here()) say({ t: 'sig', to, d: { ice: e.candidate } }); };
  pc.ondatachannel = (e) => channel(e.channel);
  if (match.side > to) return;
  try {
    // (Late is lost: each packet says all that matters.)
    channel(pc.createDataChannel('umk3', { ordered: false, maxRetransmits: 0 }));
    await pc.setLocalDescription();
    say({ t: 'sig', to, d: { sdp: pc.localDescription } });
  } catch (e) { console.warn(`direct connection: ${e}`); }
}
function signal(from, d) {
  const p = peers.get(from);
  if (!p || !d) return;
  const pc = p.pc;
  p.sigs = p.sigs.then(async () => {
    if (d.sdp) {
      await pc.setRemoteDescription(d.sdp);
      // (Candidates that came before the description they are for.)
      for (const c of p.early.splice(0)) await pc.addIceCandidate(c);
      if (d.sdp.type === 'offer') {
        await pc.setLocalDescription();
        say({ t: 'sig', to: from, d: { sdp: pc.localDescription } });
      }
    } else if (d.ice && !pc.remoteDescription) p.early.push(d.ice);
    else if (d.ice) await pc.addIceCandidate(d.ice);
  }).catch((e) => console.warn(`direct connection: ${e}`));
}

// ---------------------------------------------------------------- the lobby
export function openLobby(code = '') {
  lobby_open(...kept(), code);
  connect();
  $('umk3').focus();
}
// What is new (app/news.json): what came since this player last played, and
// from time to time whether the site has more than this page.
const NEWS_KEY = 'umk3-news';
function seenNews(id) { try { localStorage.setItem(NEWS_KEY, id); } catch { /* not kept */ } }
function startNews() {
  try {
    const was = localStorage.getItem(NEWS_KEY);
    // (Not to those who are new to the game.)
    if (was === null && localStorage.getItem('umk3-cmos') === null) seenNews(news_own());
    else news(+(was ?? 0), '');
  } catch { /* nothing is kept here */ }
  askNews();
  setInterval(askNews, 600000);
}
async function askNews() {
  if (document.hidden) return;
  try {
    const r = await fetch('news.json', { cache: 'no-cache' });
    if (r.ok) news(0, await r.text());
  } catch { /* another time */ }
}

// The invited (...?join=CODE), once the game runs.
export function invited() {
  running = true;
  startNews();
  const code = (query.get('join') || '').slice(0, 4).toUpperCase();
  if (!code) return;
  // (Not before the game has booted: its sound board is set up then.)
  const ready = setInterval(() => {
    if (frames() < 450) return;
    clearInterval(ready);
    openLobby(code);
  }, 200);
  const u = new URL(location.href);
  u.searchParams.delete('join');
  history.replaceState(null, '', u);
}
if (query.get('join')) $('net-invite').hidden = false;

$('net-leave').onclick = leave;
// In a match, Escape leaves.
window.addEventListener('keydown', (e) => {
  if (match && !match.over && e.key === 'Escape' && !lobby_is_open() && !document.fullscreenElement) setTimeout(leave);
}, true);
// The pointer, over the lobby.
for (const [ev, pressed] of [['pointermove', false], ['pointerdown', true]]) {
  $('umk3').addEventListener(ev, (e) => { if (running) lobby_point(e.clientX, e.clientY, pressed, 0); });
}
$('umk3').addEventListener('wheel', (e) => { if (running && e.deltaY) lobby_point(e.clientX, e.clientY, false, e.deltaY < 0 ? 1 : -1); }, { passive: true });

let toastTimer = 0;
function toast(t, ms) {
  $('net-toast').textContent = t;
  $('net-toast').hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { $('net-toast').hidden = true; }, ms);
}
