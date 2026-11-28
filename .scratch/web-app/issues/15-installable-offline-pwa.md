# 15: Installable PWA that works offline

Spec: .scratch/web-app/spec.md
**ADRs:** none

**Blocked by:** 01

**Status:** done

**What to build:** The web app can be installed to the home screen or desktop and opens fully offline once loaded. A new deployment is picked up the next time the app is opened, and Drawings survive updates.

- [x] Web manifest with icons and standalone display
- [x] Service worker precaching the hashed assets (JS, wasm, font, icons), fetching `index.html` network-first
- [x] No `Cache-Control` headers or Cloudflare settings relied on
- [x] Verified with the Chrome DevTools MCP: offline reload works, a new build replaces the old one
