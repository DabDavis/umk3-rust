// Online play's page side: the line to the lobby's server and the line to
// the other player. The lobby itself is the wasm's (app/src/lobby), drawn
// as the game's own; so is the game (app/src/net.rs: both sides' frames,
// rollback), which is handed each packet and gives its own to
// umk3Page.netSend. Two players' packets go straight to each other (a
// WebRTC data channel) once that works, through the server until then, or
// if it never does.
import { frames, net_id, net_start, net_receive, net_end, net_finish, net_stats, lobby_open, lobby_is_open, lobby_connected, lobby_message, lobby_say, lobby_point } from './umk3.js';

const $ = (id) => document.getElementById(id);
const BUILD = (import.meta.url.match(/\/v\/([0-9a-f]+)\//) || [])[1] || 'dev';
// (?net=URL: another server, for checks; ?relay: never directly.)
const query = new URLSearchParams(location.search);
const SERVER = query.get('net') || `${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}${location.pathname.replace(/[^/]*$/, '')}ws`;
const RTC = { iceServers: [{ urls: 'stun:stun.l.google.com:19302' }] };
const LOST_MS = 12000;
const TAPE = 0x57;   // a packet for those who watch (app/src/net.rs)

let ws = null;       // the server
let pc = null;       // the other player, directly
let dc = null;
let match = null;    // {name, side, watching, heard, timer, told, over}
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
      case 'watch': return begin({ ...m, side: 2, name: m.names.join(' vs ') });
      case 'sig': return signal(m.d);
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
    case 'hi': return say({ t: 'hi', v: 2, name: m.name, face: m.face, ver: `${BUILD}-${net_id()}` });
    case 'name': return keep(m.name, m.face);
    case 'invite': return invite(m.code);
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
const direct = () => !!dc && dc.readyState === 'open';
function begin(m) {
  if (match) drop();
  const watching = m.side === 2;
  match = { name: m.name, side: m.side, watching, heard: performance.now(), timer: 0, told: false, over: false };
  $('umk3').focus();
  toast(watching ? `Watching ${m.name}. Escape leaves.` : `Fighting ${m.name}. You are player ${m.side + 1}.`, 6000);
  try { net_start(m.side, m.seed, m.mode); } catch (e) { return end(`The match did not start: ${e}`); }
  $('net-bar').hidden = false;
  match.timer = setInterval(look, 500);
  if (!watching && !query.has('relay')) rtc(m.side === 0);
}
function got(data) {
  if (!match) return;
  match.heard = performance.now();
  net_receive(data);
}
export function netSend(p) {
  if (!match) return;
  // (A copy: p is in the wasm's memory.)
  if (p[0] === TAPE) { if (ws && ws.readyState === 1) ws.send(p.slice()); } else if (direct()) { if (dc.bufferedAmount < 8192) dc.send(p.slice()); } else if (ws && ws.readyState === 1 && ws.bufferedAmount < 8192) ws.send(p.slice());
}
function look() {
  if (!match || match.over) return;
  let s;
  try { s = JSON.parse(net_stats()); } catch { return; }
  if (match.watching) {
    $('net-info').textContent = s.behind > 90 ? `${match.name} · catching up…` : `watching ${match.name}`;
    return;
  }
  const quiet = performance.now() - match.heard;
  if (quiet > LOST_MS || (match.told && quiet > 2000)) return end(match.told ? `${match.name} left.` : `Lost touch with ${match.name}.`);
  $('net-info').textContent = quiet > 1500 ? `waiting for ${match.name}…` : `${match.name} · ${Math.round(s.ping)} ms${direct() ? '' : ' (by the server)'}`;
}
// The match is done with, here.
function drop() {
  if (!match) return;
  clearInterval(match.timer);
  match = null;
  if (pc) { pc.close(); pc = dc = null; }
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
    lobby_say(w < 0 ? 'A draw.' : w === m.side ? 'You won!' : `${m.name} won.`, false);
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
  if (confirm('Leave the match?') && match) {
    say({ t: 'leave' });
    drop();
    openLobby();
  }
}

// Straight to the other player: side 0 offers.
async function rtc(offer) {
  const p = pc = new RTCPeerConnection(RTC);
  early = [];
  const channel = (c) => {
    c.binaryType = 'arraybuffer';
    c.onopen = () => { if (pc === p) dc = c; };
    c.onmessage = (e) => { if (pc === p && e.data instanceof ArrayBuffer) got(new Uint8Array(e.data)); };
    c.onclose = () => { if (pc === p && dc === c) { dc = null; if (match && !match.over && (match.told || !ws)) end(`${match.name} left.`); } };
  };
  p.onicecandidate = (e) => { if (e.candidate && pc === p) say({ t: 'sig', d: { ice: e.candidate } }); };
  p.ondatachannel = (e) => channel(e.channel);
  if (!offer) return;
  try {
    // (Late is lost: each packet says all that matters.)
    channel(p.createDataChannel('umk3', { ordered: false, maxRetransmits: 0 }));
    await p.setLocalDescription();
    say({ t: 'sig', d: { sdp: p.localDescription } });
  } catch (e) { console.warn(`direct connection: ${e}`); }
}
let sigs = Promise.resolve();
let early = [];   // candidates that came before the description they are for
function signal(d) {
  const p = pc;
  if (!p || !d) return;
  sigs = sigs.then(async () => {
    if (d.sdp) {
      await p.setRemoteDescription(d.sdp);
      for (const c of early.splice(0)) await p.addIceCandidate(c);
      if (d.sdp.type === 'offer') {
        await p.setLocalDescription();
        say({ t: 'sig', d: { sdp: p.localDescription } });
      }
    } else if (d.ice && !p.remoteDescription) early.push(d.ice);
    else if (d.ice) await p.addIceCandidate(d.ice);
  }).catch((e) => console.warn(`direct connection: ${e}`));
}

// ---------------------------------------------------------------- the lobby
export function openLobby(code = '') {
  lobby_open(...kept(), code);
  connect();
  $('umk3').focus();
}
// The invited (...?join=CODE), once the game runs.
export function invited() {
  running = true;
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
