// Online play's page side: the lobby over the game, and the line to the
// other player. The game itself (both sides' frames, rollback) is the
// wasm's (app/src/net.rs); it is handed each packet and gives its own to
// umk3Page.netSend. The server (server/server.js) brings two players
// together; their packets then go straight to each other (a WebRTC data
// channel) once that works, through the server until then, or if it never does.
import { frames, net_id, net_start, net_receive, net_end, net_stats } from './umk3.js';

const $ = (id) => document.getElementById(id);
const BUILD = (import.meta.url.match(/\/v\/([0-9a-f]+)\//) || [])[1] || 'dev';
// (?net=URL: another server, for checks; ?relay: never directly.)
const query = new URLSearchParams(location.search);
const SERVER = query.get('net') || `${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}${location.pathname.replace(/[^/]*$/, '')}ws`;
const RTC = { iceServers: [{ urls: 'stun:stun.l.google.com:19302' }] };
const LOST_MS = 12000;

let ws = null;       // the server
let pc = null;       // the other player, directly
let dc = null;
let match = null;    // {name, side, heard, timer}
let open = false;    // the lobby is up
let afterHello = null;

export const lobbyOpen = () => open;

// ---------------------------------------------------------------- the server
function say(m) { if (ws && ws.readyState === 1) ws.send(JSON.stringify(m)); }
function hello() {
  const name = $('net-name').value.trim();
  try { localStorage.setItem('umk3-name', name); } catch { /* not kept */ }
  say({ t: 'hi', name, ver: `${BUILD}-${net_id()}` });
}
function connect() {
  if (ws && ws.readyState <= 1) return;
  line('Connecting…');
  const w = ws = new WebSocket(SERVER);
  w.binaryType = 'arraybuffer';
  w.onopen = () => {
    line('');
    hello();
    if (afterHello) { afterHello(); afterHello = null; }
  };
  w.onclose = () => {
    if (ws !== w) return;
    ws = null;
    // (A match that goes straight to the other player goes on.)
    if (match && !direct()) end('The connection was lost.');
    if (open) { show('lobby'); line('The online server cannot be reached.', true); }
  };
  w.onmessage = (e) => {
    if (typeof e.data !== 'string') return got(new Uint8Array(e.data));
    const m = JSON.parse(e.data);
    if (m.t === 'lobby') lobby(m);
    else if (m.t === 'room') {
      $('net-code-shown').textContent = m.code;
      $('net-wait-what').textContent = m.open ? 'Waiting for someone to fight. Anyone online can join.' : 'Waiting for your friend. Send them this code, or the link.';
      show('wait');
    } else if (m.t === 'start') begin(m);
    else if (m.t === 'sig') signal(m.d);
    else if (m.t === 'gone') { if (match && direct()) match.told = true; else if (match) end(`${match.name} left.`); }
    else if (m.t === 'err') { show('lobby'); line(m.m, true); }
  };
}

// ---------------------------------------------------------------- a match
const direct = () => !!dc && dc.readyState === 'open';
function begin(m) {
  match = { name: m.name, side: m.side, heard: performance.now(), timer: 0, direct: false, told: false };
  close();
  toast(`Fighting ${m.name}. You are player ${m.side + 1}.`, 6000);
  try { net_start(m.side, m.seed); } catch (e) { return end(`The match did not start: ${e}`); }
  $('net-bar').hidden = false;
  match.timer = setInterval(watch, 500);
  if (!query.has('relay')) rtc(m.side === 0);
}
function got(data) {
  if (!match) return;
  match.heard = performance.now();
  net_receive(data);
}
export function netSend(p) {
  if (!match) return;
  // (A copy: p is in the wasm's memory.)
  if (direct()) { if (dc.bufferedAmount < 8192) dc.send(p.slice()); } else if (ws && ws.readyState === 1 && ws.bufferedAmount < 8192) ws.send(p.slice());
}
function watch() {
  if (!match) return;
  const quiet = performance.now() - match.heard;
  if (quiet > LOST_MS || (match.told && quiet > 2000)) return end(match.told ? `${match.name} left.` : `Lost touch with ${match.name}.`);
  let s;
  try { s = JSON.parse(net_stats()); } catch { return; }
  $('net-info').textContent = quiet > 1500 ? `waiting for ${match.name}…` : `${match.name} · ${Math.round(s.ping)} ms${direct() ? '' : ' (by the server)'}`;
}
// The match is over (why: shown); the game is told, if it did not say so itself.
export function end(why, told) {
  if (!match) return;
  clearInterval(match.timer);
  match = null;
  if (pc) { pc.close(); pc = dc = null; }
  $('net-bar').hidden = true;
  say({ t: 'leave' });
  if (!told) net_end();
  if (why) { openLobby(); line(why, true); }
}
export function leave() {
  if (match && confirm('Leave the match?')) end('You left the match.');
}

// Straight to the other player: side 0 offers.
async function rtc(offer) {
  const p = pc = new RTCPeerConnection(RTC);
  early = [];
  const channel = (c) => {
    c.binaryType = 'arraybuffer';
    c.onopen = () => { if (pc === p) dc = c; };
    c.onmessage = (e) => { if (pc === p && e.data instanceof ArrayBuffer) got(new Uint8Array(e.data)); };
    c.onclose = () => { if (pc === p && dc === c) { dc = null; if (match && (match.told || !ws)) end(`${match.name} left.`); } };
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
function line(t, bad) { const el = $('net-line'); el.textContent = t; el.classList.toggle('bad', !!bad); }
function show(what) {
  for (const n of ['lobby', 'wait']) $(`net-${n}`).hidden = n !== what;
  if (what === 'wait') line('');
  focus(what === 'wait' ? $('net-cancel') : $('net-quick'));
}
function lobby(m) {
  $('net-online').textContent = m.online === 1 ? 'Only you are online.' : `${m.online} players online.`;
  const held = document.activeElement?.dataset?.code;
  $('net-games').replaceChildren(...m.games.map((g) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.textContent = `Fight ${g.name}`;
    b.dataset.code = g.code;
    b.onclick = () => join(g.code);
    return b;
  }));
  if (held && $('net-wait').hidden) focus(document.querySelector(`#net-games [data-code="${held}"]`) || $('net-quick'));
}
const focus = (el) => { if (open && el) el.focus(); };
function join(code) { if (code) { hello(); say({ t: 'join', code }); } }
export function openLobby() {
  open = true;
  $('net').hidden = false;
  connect();
  show('lobby');
  padWas = ~0;
  requestAnimationFrame(padLoop);
}
function close() {
  open = false;
  $('net').hidden = true;
  $('umk3').focus();
}
// The invited (…?join=CODE), once the game runs.
export function invited() {
  const code = query.get('join');
  if (!code) return;
  // (Not before the game has booted: its sound board is set up then.)
  const ready = setInterval(() => {
    if (frames() < 450) return;
    clearInterval(ready);
    afterHello = () => join(code);
    openLobby();
  }, 200);
  const u = new URL(location.href);
  u.searchParams.delete('join');
  history.replaceState(null, '', u);
}
if (query.get('join')) $('net-invite').hidden = false;

try { $('net-name').value = localStorage.getItem('umk3-name') || ''; } catch { /* none kept */ }
$('net-quick').onclick = () => { hello(); say({ t: 'quick' }); };
$('net-host').onclick = () => { hello(); say({ t: 'host' }); };
$('net-join').onclick = () => join($('net-code').value.trim().toUpperCase());
$('net-code').onkeydown = (e) => { if (e.key === 'Enter') $('net-join').click(); };
$('net-cancel').onclick = () => { say({ t: 'leave' }); show('lobby'); };
$('net-back').onclick = () => { say({ t: 'leave' }); close(); if (ws) { const w = ws; ws = null; w.close(); } };
$('net-leave').onclick = leave;
$('net-link').onclick = async () => {
  const u = new URL(location.href);
  u.search = u.hash = '';
  u.searchParams.set('join', $('net-code-shown').textContent);
  try { await navigator.clipboard.writeText(u.href); $('net-link').textContent = 'Copied'; } catch { prompt('The link:', u.href); }
  setTimeout(() => { $('net-link').textContent = 'Copy the link'; }, 1500);
};
// While the lobby is up its keys are not the game's. (Window, capturing:
// before the game's own listeners.) In a match, Escape leaves.
for (const ev of ['keydown', 'keyup']) {
  window.addEventListener(ev, (e) => {
    if (open) {
      if (ev === 'keydown' && e.key === 'Escape') (($('net-wait').hidden) ? $('net-back') : $('net-cancel')).click();
      if (ev === 'keydown' && e.key === 'Enter' && e.target === $('net-code')) $('net-join').click();
      if (ev === 'keydown' && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) { move(e.key === 'ArrowDown' ? 1 : -1); e.preventDefault(); }
      e.stopImmediatePropagation();
    } else if (match && ev === 'keydown' && e.key === 'Escape' && !document.fullscreenElement) {
      setTimeout(leave);
    }
  }, true);
}
function move(d) {
  const all = [...document.querySelectorAll('#net button, #net input')].filter((e) => e.offsetParent && !e.disabled);
  const i = all.indexOf(document.activeElement);
  focus(all[(i + d + all.length) % all.length]);
}
// Pads too.
let padWas = 0;
let padBits = () => [0, 0];
export const usePads = (f) => { padBits = f; };
function padLoop() {
  if (!open) return;
  const b = padBits().reduce((x, y) => x | y, 0);
  const now = b & ~padWas;
  padWas = b;
  if (now & 5) move(-1);
  else if (now & 10) move(1);
  else if (now & (16 | 64 | 128 | 2048)) document.activeElement?.click();
  else if (now & 256) (($('net-wait').hidden) ? $('net-back') : $('net-cancel')).click();
  requestAnimationFrame(padLoop);
}

let toastTimer = 0;
function toast(t, ms) {
  $('net-toast').textContent = t;
  $('net-toast').hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { $('net-toast').hidden = true; }, ms);
}
addEventListener('pagehide', () => say({ t: 'leave' }));
