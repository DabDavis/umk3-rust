// The installed app's service worker: the page works with no network
// (online fights and reports aside). web/build.sh fills in BUILD and FILES.
// A build's files never change under its name (v/<build>/), so they are
// served from the cache first; the pages go to the network first and fall
// back to the cached copy, so a new build shows as soon as it is published.
const BUILD = '__BUILD__';
const FILES = __FILES__;
const CACHE = `umk3-${BUILD}`;
const PAGES = ['./', './index.html', './levels.html', './app/manifest.json',
  './app/icon-192.png', './app/icon-512.png', './app/icon-maskable-512.png', './app/apple-touch-icon.png'];

self.addEventListener('install', (e) => {
  e.waitUntil(caches.open(CACHE)
    .then((c) => c.addAll([...PAGES, ...FILES.map((f) => `./v/${BUILD}/${f}`)]))
    .then(() => self.skipWaiting()));
});

self.addEventListener('activate', (e) => {
  e.waitUntil(caches.keys()
    .then((ks) => Promise.all(ks.filter((k) => k.startsWith('umk3-') && k !== CACHE).map((k) => caches.delete(k))))
    .then(() => self.clients.claim()));
});

self.addEventListener('fetch', (e) => {
  const r = e.request;
  if (r.method !== 'GET') return;
  const url = new URL(r.url);
  const scope = new URL(self.registration.scope);
  if (url.origin !== scope.origin || !url.pathname.startsWith(scope.pathname)) return;
  const rest = url.pathname.slice(scope.pathname.length);
  // the lobby, reports and news are live
  if (rest === 'ws' || rest.startsWith('reports') || rest === 'news.json') return;
  if (rest.startsWith('v/')) {
    e.respondWith(caches.match(r, { ignoreSearch: true }).then((hit) => hit || fetch(r).then((res) => {
      if (res.ok) { const copy = res.clone(); caches.open(CACHE).then((c) => c.put(r, copy)); }
      return res;
    })));
    return;
  }
  e.respondWith(fetch(r).then((res) => {
    if (res.ok && (r.mode === 'navigate' || PAGES.includes(`./${rest}`))) {
      const copy = res.clone();
      caches.open(CACHE).then((c) => c.put(r, copy));
    }
    return res;
  }).catch(() => caches.match(r, { ignoreSearch: true })
    .then((hit) => hit || (r.mode === 'navigate' ? caches.match(rest.startsWith('levels') ? './levels.html' : './index.html') : Response.error()))));
});
