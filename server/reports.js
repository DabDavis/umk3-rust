'use strict';
// Bug reports and feature requests (F3 in the browser version,
// web/page/report.js), beside the online server:
//   POST /reports/send       {kind, note, name, shot, build, platform, state, log} -> {id}
//   GET  /reports/           the public board: notes, names, pictures, statuses
//   GET  /reports/pic/ID.jpg
// Each is DIR/ID.json (and ID.jpg): what the board does not show (state,
// log) is only there. On the server:
//   node reports.js list [all]             the open ones, whole
//   node reports.js show ID
//   node reports.js set ID open|fixed|done|wontfix [what to say of it]
//   node reports.js hide ID                off the board
const fs = require('fs');
const path = require('path');
const crypto = require('crypto');

const DIR = process.env.UMK3_REPORTS || path.join(__dirname, 'reports');
const MAX_BODY = 700 * 1024, MAX_REPORTS = 2000, MAX_BYTES = 400e6;
const HOURLY = 10; // from one address
const ID = /^\d{8}-\d{6}-[0-9a-f]{4}$/;
const STATUS = { open: 'Open', fixed: 'Fixed', done: 'Added', wontfix: 'Not planned' };

const text = (s, n) => String(s ?? '').replace(/[\x00-\x08\x0b-\x1f\x7f‪-‮⁦-⁩]/g, '').trim().slice(0, n);
const file = (id, ext) => path.join(DIR, `${id}.${ext}`);
const read = (id) => JSON.parse(fs.readFileSync(file(id, 'json'), 'utf8'));
function write(r) {
  fs.writeFileSync(file(r.id, 'json.new'), JSON.stringify(r, null, 1));
  fs.renameSync(file(r.id, 'json.new'), file(r.id, 'json'));
}
function all() {
  let names = [];
  try { names = fs.readdirSync(DIR); } catch { /* none yet */ }
  const out = [];
  for (const n of names.filter((n) => n.endsWith('.json')).sort().reverse()) {
    try { out.push(read(n.slice(0, -5))); } catch { /* not one */ }
  }
  return out;
}

const seen = new Map(); // address -> times
let stored = null;      // {n, bytes} kept, once looked at
function allowed(ip) {
  const now = Date.now();
  if (seen.size > 5000) seen.clear();
  const t = (seen.get(ip) || []).filter((x) => now - x < 3600e3);
  if (t.length >= HOURLY) return false;
  t.push(now);
  seen.set(ip, t);
  return true;
}
function take(body) {
  const m = JSON.parse(body);
  const note = text(m.note, 2000);
  if (!note) throw new Error('Say what it is first.');
  fs.mkdirSync(DIR, { recursive: true });
  if (!stored) {
    const names = fs.readdirSync(DIR);
    stored = { n: names.filter((n) => n.endsWith('.json')).length, bytes: names.reduce((a, n) => a + fs.statSync(path.join(DIR, n)).size, 0) };
  }
  if (stored.n >= MAX_REPORTS || stored.bytes >= MAX_BYTES) throw new Error('There is no room for more reports now.');
  const id = `${new Date().toISOString().slice(0, 19).replace(/[-:]/g, '').replace('T', '-')}-${crypto.randomBytes(2).toString('hex')}`;
  const r = { id, at: new Date().toISOString(), kind: m.kind === 'idea' ? 'idea' : 'bug', name: text(m.name, 24), note, status: 'open', answer: '', pic: false, build: text(m.build, 40), platform: text(m.platform, 64), state: text(m.state, 4000), log: text(m.log, 40000) };
  const s = /^data:image\/jpeg;base64,([A-Za-z0-9+/=]+)$/.exec(String(m.shot ?? ''));
  const pic = s && Buffer.from(s[1], 'base64');
  if (pic && pic.length > 4 && pic[0] === 0xff && pic[1] === 0xd8 && pic[2] === 0xff) {
    fs.writeFileSync(file(id, 'jpg'), pic);
    r.pic = true;
  }
  write(r);
  stored.n++;
  stored.bytes += body.length;
  return id;
}

const esc = (s) => String(s).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
function board(kind) {
  const rs = all().filter((r) => !r.hidden && (!kind || r.kind === kind)).slice(0, 300);
  const rows = rs.map((r) => `<article class="${r.status === 'open' ? 'open' : 'shut'}">
${r.pic ? `<a href="pic/${r.id}.jpg"><img loading="lazy" src="pic/${r.id}.jpg" alt="the screen"></a>` : ''}
<div><p class="what"><b>${r.kind === 'idea' ? 'Feature request' : 'Bug'}</b> <span class="st">${esc(STATUS[r.status] || r.status)}</span> ${esc(r.name || 'someone')}, ${r.at.slice(0, 16).replace('T', ' ')} UTC</p>
<p>${esc(r.note).replace(/\n/g, '<br>')}</p>${r.answer ? `<p class="answer">${esc(r.answer)}</p>` : ''}</div></article>`);
  const tab = (k, name) => `<a href="./${k ? `?kind=${k}` : ''}"${kind === k ? ' class="on"' : ''}>${name}</a>`;
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>UMK3 reports</title><style>
:root{color-scheme:dark}body{margin:0 auto;max-width:860px;padding:20px 16px;background:#0b0b0d;color:#ececf0;font:15px/1.45 system-ui,sans-serif}
h1{font-size:22px;margin:0 0 8px}a{color:#d9a441}nav{display:flex;gap:16px;margin-bottom:16px}nav .on{color:#ececf0;text-decoration:none}
article{display:flex;gap:14px;padding:14px;margin:10px 0;background:#16161a;border:1px solid #2e2e36;border-radius:10px}
article img{width:200px;border-radius:6px;display:block}article div{flex:1;min-width:0;overflow-wrap:anywhere}p{margin:0 0 6px}
.what{color:#9d9daa;font-size:13px}.what b{color:#ececf0}.st{border:1px solid #2e2e36;border-radius:4px;padding:0 5px}.open .st{color:#d9a441}.shut .st{color:#79c08a}
.answer{border-left:3px solid #79c08a;padding-left:8px;color:#9d9daa}@media(max-width:560px){article{flex-direction:column}article img{width:100%}}
</style></head><body><h1>UMK3: bug reports and feature requests</h1><nav>${tab('', 'All')}${tab('bug', 'Bugs')}${tab('idea', 'Feature requests')}<a href="../">Play</a></nav>
${rows.join('\n') || '<p>Nothing yet. F3 in the game sends one.</p>'}</body></html>`;
}

/// A request under /reports: true if it was one.
function handle(req, res) {
  const u = new URL(req.url, 'http://x');
  const at = u.pathname;
  if (at !== '/reports' && !at.startsWith('/reports/')) return false;
  const answer = (code, type, data, more) => { res.writeHead(code, { 'Content-Type': type, 'X-Content-Type-Options': 'nosniff', ...more }); res.end(data); };
  const json = (code, o) => answer(code, 'application/json', JSON.stringify(o));
  if (req.method === 'POST' && at === '/reports/send') {
    // (JSON only: another site's form cannot send one.)
    if (!/^application\/json/.test(req.headers['content-type'] || '')) return json(415, { error: 'JSON only.' }), true;
    // nginx sets it; nothing else reaches this port
    if (!allowed(req.headers['x-real-ip'] || req.socket.remoteAddress)) return json(429, { error: 'That is many reports. Try again in an hour.' }), true;
    let parts = [], n = 0;
    req.on('data', (d) => {
      n += d.length;
      if (n > MAX_BODY) { if (parts) { parts = null; json(413, { error: 'The report is too large.' }); req.destroy(); } } else if (parts) parts.push(d);
    });
    req.on('end', () => {
      if (!parts) return;
      try { json(200, { id: take(Buffer.concat(parts).toString('utf8')) }); } catch (e) {
        console.error(`report: ${e.message}`);
        json(400, { error: e instanceof SyntaxError || e.code ? 'The report could not be taken.' : e.message });
      }
    });
    req.on('error', () => { parts = null; });
    return true;
  }
  if (req.method !== 'GET') return json(405, { error: 'No.' }), true;
  if (at === '/reports') return answer(301, 'text/plain', '', { Location: 'reports/' }), true;
  if (at === '/reports/') {
    const k = u.searchParams.get('kind');
    return answer(200, 'text/html; charset=utf-8', board(['bug', 'idea'].includes(k) ? k : ''), { 'Cache-Control': 'no-cache', 'Content-Security-Policy': "default-src 'none'; img-src 'self'; style-src 'unsafe-inline'" }), true;
  }
  const pic = /^\/reports\/pic\/([0-9a-f-]+)\.jpg$/.exec(at);
  if (pic && ID.test(pic[1])) {
    try {
      const r = read(pic[1]);
      if (r.pic && !r.hidden) return answer(200, 'image/jpeg', fs.readFileSync(file(r.id, 'jpg')), { 'Cache-Control': 'public, max-age=3600' }), true;
    } catch { /* there is none */ }
  }
  return answer(404, 'text/plain', 'not here'), true;
}
module.exports = { handle };

if (require.main === module) {
  const [cmd, id, st, ...rest] = process.argv.slice(2);
  const bad = (m) => { console.error(m); process.exit(1); };
  const show = (r) => {
    console.log(`== ${r.id} ${r.kind} ${r.status}${r.hidden ? ' hidden' : ''}, ${r.name || 'someone'}, ${r.platform}, build ${r.build}${r.pic ? `, ${file(r.id, 'jpg')}` : ''}\n${r.note}${r.answer ? `\n-> ${r.answer}` : ''}`);
  };
  if (cmd === 'list') {
    for (const r of all()) if (id === 'all' || (r.status === 'open' && !r.hidden)) show(r);
  } else if (['show', 'set', 'hide'].includes(cmd)) {
    if (!ID.test(id || '')) bad('which report?');
    const r = read(id);
    if (cmd === 'show') { show(r); console.log(`--\n${r.state}\n--\n${r.log}`); } else {
      if (cmd === 'hide') r.hidden = true;
      else if (!STATUS[st]) bad(`a status: ${Object.keys(STATUS).join(', ')}`);
      else { r.status = st; if (rest.length) r.answer = rest.join(' '); }
      write(r);
      show(r);
    }
  } else bad('node reports.js list [all] | show ID | set ID STATUS [answer] | hide ID');
}
