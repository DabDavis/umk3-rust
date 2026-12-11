'use strict';
// UMK3 online: finds two players for a match and passes what they send each
// other (their buttons). No dependencies (Node 20+); the WebSocket code is
// Fightsim's. It knows nothing of the game and has nothing of it.
//
//   node server/server.js [port]        (default 8098, on 127.0.0.1: nginx in front)
//
// Text messages are JSON. From a player:
//   {t:'hi', name, ver}   ver: what must be the same on both sides
//   {t:'quick'}           join the longest waiting open game, or open one
//   {t:'host'}            a private game: only by its code
//   {t:'join', code}   {t:'leave'}   {t:'sig', d} (WebRTC's, to the other player)
// To a player:
//   {t:'lobby', online, games: [{code, name}]}   {t:'room', code, open}
//   {t:'start', side, seed, name}   {t:'sig', d}   {t:'gone'}   {t:'err', m}
// A binary message goes to the other player as it is.
const http = require('http');
const crypto = require('crypto');
const reports = require('./reports.js');

const PORT = +(process.argv[2] || process.env.PORT || 8098);
const HOST = process.env.HOST || '127.0.0.1';
const LIMITS = { clients: 400, text: 16384, binary: 1024, perSec: 150, burst: 400, queued: 65536 };

const clients = new Set();
const rooms = new Map(); // code -> {code, open, host, guest}

// ---------------------------------------------------------------- lobby
const CODE = 'ABCDEFGHJKLMNPQRSTUVWXYZ';
function newCode() {
  for (;;) {
    let s = '';
    for (let i = 0; i < 4; i++) s += CODE[crypto.randomInt(CODE.length)];
    if (!rooms.has(s)) return s;
  }
}
const clean = (s, n) => String(s ?? '').replace(/[^\x20-\x7e]/g, '').trim().slice(0, n);
const send = (c, msg) => { if (c.sock.writable) frame(c.sock, 1, Buffer.from(JSON.stringify(msg))); };

let lobbyTimer = null;
function lobbyChanged() {
  lobbyTimer ??= setTimeout(() => {
    lobbyTimer = null;
    for (const c of clients) if (c.ver && !playing(c)) send(c, lobbyFor(c));
  }, 250);
}
const playing = (c) => !!c.room && !!c.room.guest;
function lobbyFor(c) {
  const games = [];
  for (const r of rooms.values()) {
    if (r.open && !r.guest && r.host !== c && r.host.ver === c.ver && games.length < 20) games.push({ code: r.code, name: r.host.name });
  }
  return { t: 'lobby', online: clients.size, games };
}
function host(c, open) {
  leave(c);
  const r = { code: newCode(), open, host: c, guest: null };
  rooms.set(r.code, r);
  c.room = r;
  send(c, { t: 'room', code: r.code, open });
  lobbyChanged();
}
function join(c, r) {
  leave(c);
  r.guest = c;
  c.room = r;
  const seed = crypto.randomInt(0x7fffffff);
  send(r.host, { t: 'start', side: 0, seed, name: c.name });
  send(c, { t: 'start', side: 1, seed, name: r.host.name });
  lobbyChanged();
}
function leave(c) {
  const r = c.room;
  if (!r) return;
  rooms.delete(r.code);
  for (const o of [r.host, r.guest]) {
    if (!o) continue;
    o.room = null;
    if (o !== c) send(o, { t: 'gone' });
  }
  lobbyChanged();
}
function onText(c, text) {
  let m;
  try { m = JSON.parse(text); } catch { return; }
  if (!m || typeof m !== 'object') return;
  if (m.t === 'hi') {
    c.name = clean(m.name, 16) || 'Kombatant';
    c.ver = clean(m.ver, 64) || '?';
    send(c, lobbyFor(c));
    lobbyChanged();
    return;
  }
  if (!c.ver) return;
  if (m.t === 'quick') {
    for (const r of rooms.values()) if (r.open && !r.guest && r.host !== c && r.host.ver === c.ver) return join(c, r);
    host(c, true);
  } else if (m.t === 'host') {
    host(c, false);
  } else if (m.t === 'join') {
    const r = rooms.get(clean(m.code, 8).toUpperCase());
    if (!r || r.guest || r.host === c) send(c, { t: 'err', m: 'There is no game waiting with that code.' });
    else if (r.host.ver !== c.ver) send(c, { t: 'err', m: 'You two have different versions of the game (or of a custom level). Both reload the page.' });
    else join(c, r);
  } else if (m.t === 'leave') {
    leave(c);
  } else if (m.t === 'sig' && playing(c)) {
    send(c.room.host === c ? c.room.guest : c.room.host, { t: 'sig', d: m.d });
  }
}
function onBinary(c, data) {
  if (!playing(c) || data.length > LIMITS.binary) return;
  const o = c.room.host === c ? c.room.guest : c.room.host;
  // (A player who cannot keep up misses some: each message repeats what is needed.)
  if (o.sock.writable && o.sock.writableLength < LIMITS.queued) frame(o.sock, 2, data);
}

// ---------------------------------------------------------------- WebSocket
function frame(sock, op, data) {
  const n = data.length;
  const h = n < 126 ? Buffer.from([0x80 | op, n]) : n < 65536 ? Buffer.from([0x80 | op, 126, n >> 8, n & 255]) : null;
  if (!h) return;
  sock.write(Buffer.concat([h, data]));
}
function upgrade(req, sock) {
  const key = req.headers['sec-websocket-key'];
  if (!key || (req.headers.upgrade || '').toLowerCase() !== 'websocket' || clients.size >= LIMITS.clients) { sock.destroy(); return; }
  const accept = crypto.createHash('sha1').update(key + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64');
  sock.write('HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ' + accept + '\r\n\r\n');
  sock.setNoDelay(true);
  const c = { sock, name: '', ver: '', room: null, tokens: LIMITS.burst, at: Date.now(), alive: true };
  clients.add(c);
  let buf = Buffer.alloc(0), parts = [], partsOp = 0;
  sock.on('data', (d) => {
    buf = buf.length ? Buffer.concat([buf, d]) : d;
    while (buf.length >= 2) {
      const fin = buf[0] & 0x80, op = buf[0] & 15;
      let len = buf[1] & 127, off = 2;
      if (len === 127 || !(buf[1] & 0x80)) { sock.destroy(); return; }
      if (len === 126) { if (buf.length < 4) return; len = buf.readUInt16BE(2); off = 4; }
      if (len > LIMITS.text) { sock.destroy(); return; }
      if (buf.length < off + 4 + len) return;
      const mask = buf.subarray(off, off + 4), p = Buffer.from(buf.subarray(off + 4, off + 4 + len));
      for (let i = 0; i < p.length; i++) p[i] ^= mask[i & 3];
      buf = buf.subarray(off + 4 + len);
      if (op === 8) { frame(sock, 8, Buffer.alloc(0)); sock.end(); return; }
      if (op === 9) { frame(sock, 10, p.subarray(0, 125)); continue; }
      if (op === 10) { c.alive = true; continue; }
      if (op > 2) { sock.destroy(); return; }
      if (op) { partsOp = op; parts = []; }
      parts.push(p);
      if (parts.reduce((a, b) => a + b.length, 0) > LIMITS.text) { sock.destroy(); return; }
      if (!fin) continue;
      const all = parts.length === 1 ? parts[0] : Buffer.concat(parts);
      parts = [];
      c.alive = true;
      const now = Date.now();
      c.tokens = Math.min(LIMITS.burst, c.tokens + (now - c.at) / 1000 * LIMITS.perSec);
      c.at = now;
      if (c.tokens < 1) continue;
      c.tokens--;
      if (partsOp === 2) onBinary(c, all); else onText(c, all.toString('utf8'));
    }
  });
  const gone = () => { if (clients.delete(c)) { leave(c); lobbyChanged(); } };
  for (const e of ['close', 'error', 'end']) sock.on(e, () => { gone(); sock.destroy(); });
}
setInterval(() => {
  for (const c of clients) {
    if (!c.alive) { c.sock.destroy(); continue; }
    c.alive = false;
    frame(c.sock, 9, Buffer.alloc(0));
  }
}, 20000);

// ---------------------------------------------------------------- HTTP
const server = http.createServer((req, res) => {
  if (req.url === '/health') {
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ ok: true, online: clients.size, games: rooms.size }));
    return;
  }
  if (reports.handle(req, res)) return;
  res.writeHead(404);
  res.end();
});
server.on('upgrade', (req, sock) => { if (req.url.split('?')[0].endsWith('/ws')) upgrade(req, sock); else sock.destroy(); });
server.listen(PORT, HOST, () => console.log(`umk3 online on ${HOST}:${PORT}`));
