'use strict';
// UMK3 online: the lobby (rooms, chat, who is here) and what two players in
// a fight send each other. No dependencies (Node 20+); the WebSocket code is
// Fightsim's. It knows nothing of the game and has nothing of it.
//
//   node server/server.js [port]        (default 8098, on 127.0.0.1: nginx in front)
//
// Text messages are JSON. From a player:
//   {t:'hi', v:2, name, face, ver}   ver: what must be the same on both sides
//   {t:'quick'}   the first open room with a seat, or a new one; ready at once
//   {t:'create', name, pass, listed, max, mode}   {t:'join', code, pass}
//   {t:'set', ...create's}   {t:'kick', id}   (the host's)
//   {t:'ready', on}   {t:'sit', on}   {t:'watch', on}   {t:'leave'}
//   {t:'team'}   teams: to the other team (with someone of it, if it is full)
//   {t:'chat', text}   the room's, or the main chat's out of one
//   {t:'sig', d, to}   WebRTC's, to the fighter of that place (from: whose it is)
//   {t:'result', w}   the fight is over: the side that won, -1 neither
//   {t:'ping', at, ms}   its last round trip
// To a player:
//   {t:'hi', id, name}   {t:'lobby', rooms, players}   {t:'room', ...}
//   {t:'chat', room, lines, fresh}   {t:'left', why}   {t:'err', m, pass?}
//   {t:'start', side, seed, mode, name, n, mate, here}   {t:'watch', seed, mode, names}
//   {t:'over', w, why}   {t:'sig', d}   {t:'gone'}   {t:'pong', at}
// A room is a line of players: its first two (not sitting out) fight once
// both are ready; the winner stays, the loser goes to the end.
// Mode 2 is two on two with a player for each fighter: the line's first four
// (each on the team they chose, or put where there is room). A fighter's
// place (side, above) is then 0 and 2 in one team, 1 and 3 in the other,
// the even ones side 0. Two or three may fight, once all of the room's are
// ready: a team of one plays both its fighters (here: the places with a
// player; an empty one's fighter is its mate's).
// A fighter's binary message goes to the others as it is; one that starts
// with a W is the fight's tape (both sides' buttons), for those who watch.
// A line for everyone: curl -d '{"text":"..."}' http://127.0.0.1:8098/notice
const http = require('http');
const crypto = require('crypto');
const reports = require('./reports.js');
const { offends, mask } = require('./filter.js');

const PORT = +(process.argv[2] || process.env.PORT || 8098);
const HOST = process.env.HOST || '127.0.0.1';
const LIMITS = { clients: 400, rooms: 200, members: 8, text: 16384, binary: 1100, perSec: 150, burst: 400, queued: 65536, tape: 4 << 20 };
const COUNT_MS = 3000;
const CHAT_KEEP = 50;

const clients = new Set();
const rooms = new Map(); // code -> room
const mainChat = [];
let nextId = 1;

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
const whole = (v, lo, hi, d) => { const n = Math.floor(Number(v)); return n >= lo && n <= hi ? n : d; };
const send = (c, msg) => { if (c.sock.writable) frame(c.sock, 1, Buffer.from(JSON.stringify(msg))); };
const err = (c, m, more) => send(c, { t: 'err', m, ...more });

let lobbyTimer = null;
function lobbyChanged() {
  lobbyTimer ??= setTimeout(() => {
    lobbyTimer = null;
    const here = [...clients].filter((c) => c.ver);
    const players = here.slice(0, 100).map((c) => ({ name: c.name, face: c.face, room: c.room && c.room.listed ? c.room.name : '', where: !c.room ? 0 : c.room.fight ? 2 : 1 }));
    for (const c of here) if (!fighting(c)) send(c, lobbyFor(c, players, here.length));
  }, 250);
}
function lobbyFor(c, players, online) {
  const list = [];
  for (const r of rooms.values()) {
    if (!r.listed || list.length >= 50) continue;
    const h = r.line[0] && r.host;
    list.push({ code: r.code, name: r.name, host: h.name, face: h.face, n: r.line.length, max: r.max, mode: r.mode, lock: !!r.pass, fight: !!r.fight, ok: h.ver === c.ver });
  }
  return { t: 'lobby', rooms: list, players, online };
}

// ---- chat
function say(list, line) {
  list.push(line);
  if (list.length > CHAT_KEEP) list.shift();
}
function roomSay(r, u, x) {
  const line = { u, x };
  say(r.chat, line);
  for (const m of r.line) send(m, { t: 'chat', room: true, lines: [line] });
}
function mainSay(u, x) {
  const line = { u, x };
  say(mainChat, line);
  for (const m of clients) if (m.ver && !m.room) send(m, { t: 'chat', room: false, lines: [line] });
}
function notice(text) {
  const line = { u: '', x: text };
  say(mainChat, line);
  for (const r of rooms.values()) say(r.chat, line);
  for (const m of clients) if (m.ver) send(m, { t: 'chat', room: !!m.room, lines: [line], notice: true });
}
function chat(c, text) {
  const x = mask(clean(text, 120));
  if (!x) return;
  const now = Date.now();
  c.said = c.said.filter((t) => now - t < 10000);
  if (c.said.length >= 6) return err(c, 'Easy: that is a lot of chat.');
  c.said.push(now);
  if (c.room) roomSay(c.room, c.name, x); else mainSay(c.name, x);
}

// ---- rooms
const need = (r) => (r.mode === 2 ? 4 : 2);
const next = (r) => r.line.filter((m) => !m.sit).slice(0, need(r));
// The two teams of those up next: by their choice (team 0, 1; -1 none) while
// there is room, the rest where there is, the first team filled first.
function teams(up) {
  const t = [[], []];
  for (const m of up) if (m.team >= 0 && t[m.team].length < 2) t[m.team].push(m);
  for (const m of up) {
    if (t[0].includes(m) || t[1].includes(m)) continue;
    t[t[0].length < Math.ceil(up.length / 2) ? 0 : t[1].length < 2 ? 1 : 0].push(m);
  }
  // (Each in line order.)
  for (const s of t) s.sort((a, b) => up.indexOf(a) - up.indexOf(b));
  return t;
}
// Their places in the fight: a team's two on the same side (null: nobody).
function placed(r, up) {
  if (need(r) !== 4) return up;
  const [a, b] = teams(up);
  return [a[0] || null, b[0] || null, a[1] || null, b[1] || null];
}
// (Enough for a fight: someone on each side.)
const full = (r, places) => places.length === need(r) && !!places[0] && !!places[1];
const fighting = (c) => !!c.room && !!c.room.fight && c.room.fight.p.includes(c);
const others = (c) => c.room.fight.p.filter((m) => m && m !== c);
function roomChanged(r) {
  // (Those to fight next, ready or no longer.)
  const two = r.fight ? [] : next(r);
  const on = (need(r) === 4 ? two.length >= 2 && full(r, placed(r, two)) : two.length === need(r)) && two.every((m) => m.ready);
  const same = r.count && r.count.two.length === two.length && r.count.two.every((m, i) => m === two[i]);
  if (r.count && !(on && same)) { clearTimeout(r.count.timer); r.count = null; }
  if (on && !r.count) r.count = { two, at: Date.now() + COUNT_MS, timer: setTimeout(() => startFight(r, two), COUNT_MS) };
  if (!r.told) {
    r.told = true;
    setImmediate(() => { r.told = false; for (const m of r.line) send(m, roomFor(r, m)); });
  }
}
function roomFor(r, c) {
  const up = r.fight ? r.fight.p : placed(r, next(r));
  return {
    t: 'room', code: r.code, name: r.name, mode: r.mode, max: r.max, listed: r.listed, pass: c === r.host ? r.pass : '', lock: !!r.pass,
    host: r.host.id, me: c.id, fight: !!r.fight, count: r.count ? Math.max(0, r.count.at - Date.now()) : -1,
    up: Array.from(up, (m) => (m ? m.id : 0)),
    line: r.line.map((m) => ({ id: m.id, name: m.name, face: m.face, ready: m.ready, sit: m.sit, ms: m.ms, wins: m.wins, team: m.team })),
  };
}
function settings(c, m, was) {
  const name = clean(m.name, 24) || `${c.name}'s room`;
  if (offends(name)) { err(c, 'Not with that name.'); return null; }
  return { name, pass: clean(m.pass, 12).toUpperCase(), listed: m.listed !== false, mode: whole(m.mode, 0, 2, 0), max: Math.max(whole(m.max, 2, LIMITS.members, 4), m.mode === 2 ? 4 : 2, was ? was.line.length : 0) };
}
function create(c, m) {
  const s = settings(c, m);
  if (!s) return null;
  if (rooms.size >= LIMITS.rooms) { err(c, 'There are too many rooms.'); return null; }
  leave(c);
  const r = { code: newCode(), ...s, host: c, line: [], chat: [], kicked: new Set(), fight: null, count: null, told: false };
  rooms.set(r.code, r);
  enter(c, r);
  return r;
}
function enter(c, r) {
  leave(c);
  Object.assign(c, { room: r, ready: false, sit: false, wins: 0, team: -1 });
  r.line.push(c);
  send(c, { t: 'chat', room: true, lines: r.chat, fresh: true });
  roomSay(r, '', `${c.name} is here.`);
  roomChanged(r);
  lobbyChanged();
}
function join(c, m) {
  const r = rooms.get(clean(m.code, 8).toUpperCase());
  if (!r) return err(c, 'There is no room with that code.');
  if (r === c.room) return;
  if (r.host.ver !== c.ver) return err(c, 'That room has another version of the game (or a custom level). Both need the newest: reload the page, or download it again.');
  if (r.kicked.has(c.id)) return err(c, 'The host put you out of that room.');
  if (r.line.length >= r.max) return err(c, 'That room is full.');
  if (r.pass && clean(m.pass, 12).toUpperCase() !== r.pass) {
    const now = Date.now();
    c.tries = c.tries.filter((t) => now - t < 60000);
    if (m.pass) c.tries.push(now);
    if (c.tries.length > 8) return err(c, 'Too many wrong passwords: wait a minute.');
    return err(c, m.pass ? 'That is not its password.' : 'That room has a password.', { pass: r.code });
  }
  enter(c, r);
}
function quick(c) {
  let to = null;
  for (const r of rooms.values()) {
    if (r === c.room || !r.listed || r.pass || r.line.length >= r.max || r.host.ver !== c.ver || r.kicked.has(c.id)) continue;
    // (One without a fight first.)
    if (!to || (to.fight && !r.fight)) to = r;
  }
  if (to) enter(c, to); else if (!create(c, { max: 4 })) return;
  c.ready = true;
  roomChanged(c.room);
}
function leave(c, why) {
  const r = c.room;
  if (!r) return;
  if (r.fight) {
    r.fight.watch.delete(c);
    if (r.fight.p.includes(c)) endFight(r, -1, `${c.name} left.`, c);
  }
  r.line = r.line.filter((m) => m !== c);
  Object.assign(c, { room: null, ready: false, sit: false, wins: 0, team: -1 });
  if (clients.has(c)) send(c, { t: 'left', why: why || '' });
  if (!r.line.length) {
    if (r.count) clearTimeout(r.count.timer);
    rooms.delete(r.code);
  } else {
    roomSay(r, '', why ? `${c.name} was put out.` : `${c.name} left.`);
    if (r.host === c) {
      r.host = r.line[0];
      roomSay(r, '', `${r.host.name} is the host now.`);
    }
    roomChanged(r);
  }
  if (clients.has(c)) send(c, { t: 'chat', room: false, lines: mainChat, fresh: true });
  lobbyChanged();
}

// ---- fights
function startFight(r, up) {
  const two = placed(r, up);
  // (The names of a side.)
  const team = (s) => two.filter((m, i) => m && i % 2 === s).map((m) => m.name).join(' & ');
  r.count = null;
  const seed = crypto.randomInt(0x7fffffff);
  const here = two.map((m) => !!m);
  // (Who fought on which team: so they stay, if they choose nothing else.)
  two.forEach((m, i) => { if (m && need(r) === 4) m.team = i % 2; });
  r.fight = { p: two, seed, names: [team(0), team(1)], tape: [], size: 0, watch: new Set(), votes: two.map((m) => (m ? null : -2)), timer: null };
  two.forEach((m, side) => { if (!m) return; m.ready = false; send(m, { t: 'start', side, seed, mode: r.mode, name: team(1 - side % 2), n: two.length, mate: two[side ^ 2]?.name || '', here }); });
  for (const m of r.line) if (!two.includes(m) && !m.sit) watch(m);
  roomChanged(r);
  lobbyChanged();
}
// To the other team; if it is full, one of it comes to this one.
function switchTeam(r, c) {
  const up = next(r);
  const t = teams(up);
  const now = t[0].includes(c) ? 0 : t[1].includes(c) ? 1 : c.team === 1 ? 1 : 0;
  const to = 1 - now;
  if (t[to].length >= 2 && up.includes(c)) t[to][1].team = now;
  c.team = to;
  roomSay(r, '', `${c.name} is on team ${to ? 'B' : 'A'}.`);
  roomChanged(r);
}
function watch(c) {
  const f = c.room && c.room.fight;
  if (!f || f.p.includes(c) || f.watch.has(c) || f.size > LIMITS.tape) return;
  send(c, { t: 'watch', seed: f.seed, mode: c.room.mode, names: f.names });
  for (const d of f.tape) frame(c.sock, 2, d);
  f.watch.add(c);
}
// A fighter's word that the fight is over; the others' is waited for.
function result(c, w) {
  const r = c.room, f = r.fight;
  f.votes[f.p.indexOf(c)] = w;
  const said = f.votes.filter((v) => v !== -2);
  if (said.every((v) => v !== null)) endFight(r, said.every((v) => v === w) ? w : -1);
  else f.timer ??= setTimeout(() => { if (r.fight === f) endFight(r, w); }, 3000);
}
// (by: who left, which ended it.)
function endFight(r, w, why, by) {
  const f = r.fight;
  clearTimeout(f.timer);
  r.fight = null;
  const p = f.p.filter(Boolean);
  for (const m of p) m.ready = false;
  if (w === 0 || w === 1) {
    const won = f.p.filter((m, i) => m && i % 2 === w), lost = f.p.filter((m, i) => m && i % 2 !== w);
    for (const m of won) m.wins++;
    for (const m of lost) m.wins = 0;
    r.line = [...won, ...r.line.filter((m) => !p.includes(m)), ...lost];
    const row = Math.min(...won.map((m) => m.wins));
    roomSay(r, '', `${f.names[w]} beat${won.length > 1 ? '' : 's'} ${f.names[1 - w]}${row > 1 ? `: ${row} in a row!` : '.'}`);
  }
  for (const m of p) if (m !== by) send(m, why ? { t: 'gone', why } : { t: 'over', w });
  for (const m of f.watch) send(m, { t: 'over', w, why });
  roomChanged(r);
  lobbyChanged();
}

function onText(c, text) {
  let m;
  try { m = JSON.parse(text); } catch { return; }
  if (!m || typeof m !== 'object') return;
  if (m.t === 'hi') {
    if (m.v !== 3) return err(c, 'There is a new version of the game: reload the page, or download it again.');
    let name = clean(m.name, 12).toUpperCase() || 'KOMBATANT';
    if (offends(name)) return err(c, 'Not with that name.', { name: true });
    const taken = new Set([...clients].filter((o) => o !== c && o.ver).map((o) => o.name));
    for (let n = 2, base = name.slice(0, 10); taken.has(name); n++) name = base + n;
    const first = !c.ver;
    Object.assign(c, { name, face: whole(m.face, 0, 63, 0), ver: clean(m.ver, 64) || '?' });
    send(c, { t: 'hi', id: c.id, name });
    if (first) send(c, { t: 'chat', room: false, lines: mainChat, fresh: true });
    if (c.room) roomChanged(c.room);
    lobbyChanged();
    return;
  }
  if (!c.ver) return;
  const r = c.room;
  switch (m.t) {
    case 'ping': {
      send(c, { t: 'pong', at: m.at });
      const ms = whole(m.ms, 0, 9999, -1), moved = Math.abs(ms - c.ms) >= 15 || (c.ms < 0 && ms >= 0);
      if (moved && ms >= 0) { c.ms = ms; if (r) roomChanged(r); }
      break;
    }
    case 'quick': quick(c); break;
    case 'create': create(c, m); break;
    case 'join': join(c, m); break;
    case 'leave': leave(c); break;
    case 'chat': chat(c, m.text); break;
    case 'ready': if (r && !fighting(c)) { c.ready = !!m.on; if (m.on) c.sit = false; roomChanged(r); } break;
    case 'sit': if (r && !fighting(c)) {
      c.sit = !!m.on;
      c.ready = false;
      r.line = [...r.line.filter((x) => x !== c), c];
      roomChanged(r);
    } break;
    case 'team': if (r && r.mode === 2 && !fighting(c)) switchTeam(r, c); break;
    case 'watch': if (r && r.fight) { if (m.on) watch(c); else r.fight.watch.delete(c); } break;
    case 'set': if (r && r.host === c) {
      const s = settings(c, m, r);
      if (s) { Object.assign(r, s); roomSay(r, '', 'The host changed the room.'); roomChanged(r); lobbyChanged(); }
    } break;
    case 'kick': if (r && r.host === c) {
      const out = r.line.find((x) => x.id === m.id);
      if (out && out !== c) { r.kicked.add(out.id); leave(out, 'The host put you out of the room.'); }
    } break;
    case 'sig': if (fighting(c)) {
      const p = r.fight.p, from = p.indexOf(c), o = p[whole(m.to, 0, 3, 1 - from)];
      if (o && o !== c) send(o, { t: 'sig', d: m.d, from });
    } break;
    case 'result': if (fighting(c)) result(c, m.w === 0 || m.w === 1 ? m.w : -1); break;
  }
}
function onBinary(c, data) {
  if (!fighting(c) || data.length > LIMITS.binary) return;
  const f = c.room.fight;
  if (data[0] === 0x57) {
    if (f.p[0] !== c || f.size > LIMITS.tape) return;
    f.tape.push(data);
    f.size += data.length;
    for (const o of f.watch) {
      if (o.sock.writableLength < LIMITS.tape) frame(o.sock, 2, data);
      else { f.watch.delete(o); send(o, { t: 'over', w: -1, why: 'Your connection is too slow to watch.' }); }
    }
    return;
  }
  // (A player who cannot keep up misses some: each message repeats what is needed.)
  for (const o of others(c)) if (o.sock.writable && o.sock.writableLength < LIMITS.queued) frame(o.sock, 2, data);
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
  const c = { sock, id: nextId++, name: '', face: 0, ver: '', room: null, ready: false, sit: false, wins: 0, team: -1, ms: -1, said: [], tries: [], tokens: LIMITS.burst, at: Date.now(), alive: true };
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
    res.end(JSON.stringify({ ok: true, online: clients.size, rooms: rooms.size }));
    return;
  }
  // (Not proxied: only from this machine.)
  if (req.url === '/notice' && req.method === 'POST') {
    let body = '';
    req.on('data', (d) => { if (body.length < 4096) body += d; });
    req.on('end', () => {
      let text = '';
      try { text = clean(JSON.parse(body).text, 120); } catch { /* none */ }
      if (text) notice(text);
      res.writeHead(text ? 200 : 400);
      res.end();
    });
    return;
  }
  if (reports.handle(req, res)) return;
  res.writeHead(404);
  res.end();
});
server.on('upgrade', (req, sock) => { if (req.url.split('?')[0].endsWith('/ws')) upgrade(req, sock); else sock.destroy(); });
server.listen(PORT, HOST, () => console.log(`umk3 online on ${HOST}:${PORT}`));

// A restart, said to everyone first.
process.on('SIGTERM', () => {
  notice('The server is restarting, back in a moment.');
  setTimeout(() => process.exit(0), 1000);
});
