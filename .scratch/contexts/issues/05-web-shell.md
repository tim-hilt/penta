# 05: Web shell: five Contexts with routes

Spec: .scratch/contexts/spec.md
**ADRs:** ADR-0014, ADR-0015

**Blocked by:** None (can start immediately)

**Status:** in-review

**What to build:** The web app opens on the same five Contexts: a sidebar with icons and names, a bottom tab bar under the phone media query (moved from the Drawing layout into the shell). Drawings works as today; an open Drawing fills the page. Tasks, Notes and Bookmarks show "Coming soon", Books "Not available on the web yet". Each Context has a path route (`/tasks`, `/drawings`, …); `/` goes to the last Context (per Device, Tasks first); switching pushes a History entry and back and forward work. A first-visit deep link renders the app (busybox `httpd` falls back to `index.html`), navigations are answered from the service worker's cache offline, and the dev server serves `index.html` for every path. Settings is a gear in the shell. The web code is grouped per Context; a new ADR records path routes over hash routes.

- [x] Sidebar on wide screens, bottom tab bar at phone widths, hand-written inline SVG icons, no new dependency
- [x] Path routes for every Context; `/` redirects to the last Context; back and forward restore the Context
- [ ] A deep link works on first visit through the Docker image and in the dev server, and offline after the first visit (dev server and service worker checked in Chromium; review fixed `E404:/index.html` to `E404:index.html`, as an absolute path names a file outside the site; the Docker image still could not be built: the Docker daemon fails with an I/O error)
- [x] All asset URLs load under nested paths
- [x] One navigation module, tested in Vitest: routes to state and back, History entries, last Context, unknown paths
- [x] ADR: web path routes with server and service worker fallbacks
- [x] Checked by eye with the Chrome DevTools MCP at phone and desktop widths, no console errors
