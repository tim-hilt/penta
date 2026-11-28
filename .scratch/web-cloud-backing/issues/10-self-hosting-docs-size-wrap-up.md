# 10: Self-hosting docs, size measurement and wrap-up

Spec: .scratch/web-cloud-backing/spec.md
**ADRs:** ADR-0016

**Blocked by:** 08, 09

**Status:** in-review

**What to build:** A self-hoster running rclone (as for Leaf, behind a Cloudflare Tunnel) can make the web app use the same server, and the cost of the feature is recorded. The self-hosting guide gets a web app section; the wasm's size before and after Cloud Backing is recorded in ADR-0016; the web app spec no longer lists Cloud Backing (WebDAV) as out of scope. Finally the web app is checked against the real server.

- [x] Guide: add `--allow-origin https://<web app host>` to the rclone service (one origin per server, shared with Leaf and the native app), check the installed rclone knows the flag, check the preflight through the tunnel with `curl -X OPTIONS` and an `Origin` header, servers that can't be used (those that can't allow an origin, e.g. stock Nextcloud), local development with a second rclone allowing `http://localhost:3000`; the Connect failures list gains the CORS cause
- [x] The wasm size (bytes, from the production build) before and after the feature, recorded in ADR-0016's consequences
- [x] Cloud Backing (WebDAV) removed from the web app spec's Out of Scope
- [ ] By hand (human): the deployed web app Connects to the Pi's rclone through the tunnel and Syncs a Drawing with a native Device in both directions
