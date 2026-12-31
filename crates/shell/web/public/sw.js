/* Kill switch: this game no longer ships a service worker (the PWA was removed).
   Browsers that installed the old one fetch this file on their next visit; it deletes the offline cache,
   unregisters itself and reloads open tabs so they load the live site. */
self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', (e) => {
  e.waitUntil((async () => {
    for (const k of await caches.keys()) await caches.delete(k);
    await self.registration.unregister();
    for (const c of await self.clients.matchAll({ type: 'window' })) c.navigate(c.url);
  })());
});
