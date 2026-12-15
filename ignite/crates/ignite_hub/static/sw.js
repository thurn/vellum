// The dashboard no longer uses a service worker. An earlier one answered every
// page from its cache and revalidated in the background, so a page opened
// after a while showed old content until the hub answered. Browsers that
// installed it fetch this file when they check for an update; this version
// takes over at once, deletes the old caches, unregisters itself and reloads
// the open pages, which then load from the hub directly.

self.addEventListener("install", () => self.skipWaiting());

self.addEventListener("activate", (event) =>
    event.waitUntil(
        (async () => {
            for (const name of await caches.keys()) {
                if (name.startsWith("cirrus-")) await caches.delete(name);
            }
            await self.registration.unregister();
            const windows = await self.clients.matchAll({ type: "window" });
            for (const client of windows) client.navigate(client.url);
        })(),
    ),
);
