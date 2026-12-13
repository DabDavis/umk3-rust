'use strict';
// The lobby's rules, on a server of its own: node server/test.js (Node 22+).
const { spawn } = require('child_process');
const assert = require('assert');
const http = require('http');
const PORT = 8197;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function player(name, ver = 'a') {
  const ws = new WebSocket(`ws://127.0.0.1:${PORT}/ws`);
  ws.binaryType = 'arraybuffer';
  const p = { ws, got: [], bin: [], say: (m) => ws.send(JSON.stringify(m)), last: (t) => p.got.filter((m) => m.t === t).at(-1), id: 0 };
  ws.onmessage = (e) => (typeof e.data === 'string' ? p.got.push(JSON.parse(e.data)) : p.bin.push(new Uint8Array(e.data)));
  return new Promise((done) => {
    ws.onopen = async () => {
      p.say({ t: 'hi', v: 3, name, face: 3, ver });
      await sleep(80);
      p.id = p.last('hi')?.id;
      done(p);
    };
  });
}
const fightOf = (p) => p.got.filter((m) => m.t === 'start').length;

async function run() {
  const a = await player('Ann'), b = await player('Bob'), c = await player('Ann'), old = await player('Old', 'z');
  assert.equal(a.last('hi').name, 'ANN');
  assert.equal(c.last('hi').name, 'ANN2', 'names are one of a kind');

  // chat out of rooms, filtered and slowed
  a.say({ t: 'chat', text: 'hello shit' });
  await sleep(60);
  assert.deepEqual(b.last('chat').lines, [{ u: 'ANN', x: 'hello ****' }]);
  for (let i = 0; i < 8; i++) b.say({ t: 'chat', text: `x${i}` });
  await sleep(60);
  assert(b.last('err').m.includes('chat'));

  // a room with a password
  a.say({ t: 'create', name: 'Mine', pass: 'abc', listed: true, max: 3, mode: 1 });
  await sleep(350);
  const r = a.last('room');
  assert.equal(r.name, 'Mine');
  assert.equal(r.pass, 'ABC');
  assert.equal(b.last('lobby').rooms[0].lock, true);
  assert.equal(old.last('lobby').rooms[0].ok, false);
  b.say({ t: 'join', code: r.code });
  await sleep(60);
  assert.equal(b.last('err').pass, r.code);
  b.say({ t: 'join', code: r.code, pass: 'nope' });
  await sleep(60);
  assert(!b.last('room'));
  b.say({ t: 'join', code: r.code, pass: 'abc' });
  c.say({ t: 'join', code: r.code, pass: 'ABC' });
  old.say({ t: 'join', code: r.code, pass: 'ABC' });
  await sleep(80);
  assert.equal(b.last('room').pass, '', 'the password is the host\'s');
  assert.equal(b.last('room').line.length, 3);
  assert(old.last('err').m.includes('version'));

  // ready, and not, and ready
  a.say({ t: 'ready', on: true });
  b.say({ t: 'ready', on: true });
  await sleep(100);
  assert(a.last('room').count > 2000);
  b.say({ t: 'ready', on: false });
  await sleep(100);
  assert.equal(a.last('room').count, -1);
  b.say({ t: 'ready', on: true });
  await sleep(3300);
  assert.deepEqual([a.last('start').side, b.last('start').side, a.last('start').mode], [0, 1, 1]);
  assert.equal(a.last('start').seed, b.last('start').seed);
  assert.deepEqual(c.last('watch').names, ['ANN', 'BOB']);

  // packets across, the tape to those who watch, also from the start
  a.ws.send(new Uint8Array([3, 1]));
  a.ws.send(new Uint8Array([0x57, 1]));
  b.ws.send(new Uint8Array([0x57, 9]));
  await sleep(60);
  assert.deepEqual(b.bin.map((x) => [...x]), [[3, 1]]);
  assert.deepEqual(c.bin.map((x) => [...x]), [[0x57, 1]], 'only side 0 has the tape');
  c.say({ t: 'watch', on: false });
  c.say({ t: 'watch', on: true });
  await sleep(60);
  assert.equal(c.bin.length, 2);

  // the winner stays, the loser goes to the end
  a.say({ t: 'result', w: 1 });
  b.say({ t: 'result', w: 1 });
  await sleep(80);
  assert.equal(c.last('over').w, 1);
  assert.deepEqual(a.last('room').line.map((m) => m.name), ['BOB', 'ANN2', 'ANN']);
  assert.equal(a.last('room').line[0].wins, 1);
  assert.equal(a.last('room').host, a.id);

  // one leaves in a fight
  b.say({ t: 'ready', on: true });
  c.say({ t: 'ready', on: true });
  await sleep(3300);
  assert.equal(fightOf(c), 1);
  c.ws.close();
  await sleep(80);
  assert(b.last('gone').why.includes('ANN2'));
  assert.equal(a.last('over').w, -1);

  // put out, and not let in again; the host leaves
  a.say({ t: 'kick', id: b.id });
  await sleep(60);
  assert(b.last('left').why.includes('host'));
  b.say({ t: 'join', code: r.code, pass: 'abc' });
  await sleep(60);
  assert(b.last('err').m.includes('put you out'));
  a.say({ t: 'leave' });

  // quick: one opens, the other finds it, both ready at once
  await sleep(60);
  b.say({ t: 'quick' });
  await sleep(60);
  a.say({ t: 'quick' });
  await sleep(100);
  assert.equal(a.last('room').code, b.last('room').code);
  assert(a.last('room').count > 0);
  b.say({ t: 'sit', on: true });
  await sleep(100);
  assert.equal(a.last('room').count, -1);
  b.ws.close();
  await sleep(80);
  assert.equal(a.last('room').host, a.id, 'the next one hosts');

  // two on two with four: teams, places, packets to the other three, the teams in line
  const t = [];
  for (const n of ['T1', 'T2', 'T3', 'T4', 'T5']) t.push(await player(n, 'teams'));
  t[0].say({ t: 'create', name: 'Teams', max: 2, mode: 2 });
  await sleep(60);
  const tr = t[0].last('room');
  assert.equal(tr.max, 4, 'four seats at least');
  for (const p of t.slice(1, 4)) { p.say({ t: 'join', code: tr.code }); await sleep(40); }
  t[0].say({ t: 'set', name: 'Teams', max: 5, mode: 2 });
  await sleep(40);
  t[4].say({ t: 'join', code: tr.code });
  for (const p of t.slice(0, 3)) p.say({ t: 'ready', on: true });
  await sleep(100);
  assert.equal(t[0].last('room').count, -1, 'three are not enough');
  t[3].say({ t: 'ready', on: true });
  await sleep(3300);
  assert.deepEqual(t.slice(0, 4).map((p) => p.last('start').side), [0, 2, 1, 3]);
  assert.equal(t[0].last('start').name, 'T3 & T4');
  assert.equal(t[0].last('start').mate, 'T2');
  assert.equal(t[0].last('start').n, 4);
  assert.deepEqual(t[4].last('watch').names, ['T1 & T2', 'T3 & T4']);
  t[2].ws.send(new Uint8Array([4, 1]));
  t[1].say({ t: 'sig', d: { x: 1 }, to: 3 });
  await sleep(60);
  assert.deepEqual(t.map((p) => p.bin.length), [1, 1, 0, 1, 0]);
  assert.deepEqual(t.map((p) => p.last('sig')?.from), [undefined, undefined, undefined, 2, undefined]);
  for (const p of t.slice(0, 4)) p.say({ t: 'result', w: 1 });
  await sleep(80);
  assert.deepEqual(t[0].last('room').line.map((m) => m.name), ['T3', 'T4', 'T5', 'T1', 'T2']);
  assert.equal(t[0].last('room').line[1].wins, 1);
  assert(t[0].last('chat').lines[0].x.includes('T3 & T4 beat T1 & T2'));
  for (const p of t) p.ws.close();
  await sleep(60);

  // teams with three: switching, then a team of one (both its fighters)
  const u = [];
  for (const n of ['U1', 'U2', 'U3']) u.push(await player(n, 'teams'));
  u[0].say({ t: 'create', name: 'Three', max: 4, mode: 2 });
  await sleep(60);
  for (const p of u.slice(1)) { p.say({ t: 'join', code: u[0].last('room').code }); await sleep(40); }
  await sleep(40);
  assert.deepEqual(u[0].last('room').up, [u[0].id, u[2].id, u[1].id, 0], 'first team filled first');
  u[2].say({ t: 'team' });
  await sleep(60);
  assert.deepEqual(u[0].last('room').up, [u[0].id, u[1].id, u[2].id, 0], 'the full team gives one');
  assert.equal(u[2].last('room').line.find((m) => m.id === u[2].id).team, 0);
  u[0].say({ t: 'team' });
  await sleep(60);
  assert.deepEqual(u[0].last('room').up, [u[2].id, u[0].id, 0, u[1].id], 'U1 to team B');
  for (const p of u) p.say({ t: 'ready', on: true });
  await sleep(3300);
  assert.deepEqual(u.map((p) => p.last('start').side), [1, 3, 0]);
  assert.deepEqual(u[2].last('start').here, [true, true, false, true]);
  assert.equal(u[2].last('start').mate, '');
  assert.equal(u[2].last('start').name, 'U1 & U2');
  for (const p of u) p.say({ t: 'result', w: 0 });
  await sleep(80);
  assert.equal(u[2].last('room').line[0].name, 'U3');
  assert.equal(u[2].last('room').fight, false);
  // two alone: one each
  u[1].ws.close();
  await sleep(80);
  for (const p of [u[0], u[2]]) p.say({ t: 'ready', on: true });
  await sleep(3300);
  assert.deepEqual([u[2].last('start').side, u[0].last('start').side], [0, 1]);
  assert.deepEqual(u[0].last('start').here, [true, true, false, false]);
  for (const p of u) p.ws.close();
  await sleep(60);

  // a notice
  await new Promise((done) => { const q = http.request({ port: PORT, path: '/notice', method: 'POST' }, done); q.end('{"text":"Soon."}'); });
  await sleep(60);
  assert.equal(a.last('chat').lines[0].x, 'Soon.');
  assert(a.last('chat').notice);
  console.log('all well');
}

const srv = spawn(process.execPath, [`${__dirname}/server.js`, String(PORT)], { stdio: ['ignore', 'ignore', 'inherit'] });
sleep(400).then(run).then(() => 0, (e) => { console.error(e); return 1; }).then((code) => { srv.kill('SIGKILL'); process.exit(code); });
