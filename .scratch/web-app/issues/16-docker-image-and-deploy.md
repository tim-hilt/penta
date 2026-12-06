# 16: Docker image and deploy to the Pi

Spec: .scratch/web-app/spec.md
**ADRs:** none

**Blocked by:** 01

**Status:** ready-for-human

**What to build:** a tiny image of the web app, built by CI on every push to `main` and rolled out on the Raspberry Pi by Watchtower (`docs/deploy.md`), reachable through the unchanged Cloudflare tunnel.

- [x] Multi-stage Dockerfile: `rust:slim` with the wasm target and a prebuilt `wasm-bindgen` builds the wasm; `oven/bun` runs `bun install --frozen-lockfile` and the production build; `lipanski/docker-static-website` serves it on port 80 with an `httpd.conf` mapping `.wasm` to `application/wasm`
- [x] Build stages run on the build platform; only the final stage targets `linux/arm64`
- [x] `.github/workflows/web-image.yml` pushes `ghcr.io/tim-hilt/penta` (`latest`, `sha-<commit>`)
- [ ] Human: move the Pi's compose file to `~/homelab`, switch `penta` to the ghcr image, add Watchtower, move the tunnel token to `.env` and rotate it
- [ ] The deployed site loads, renders `?sample` and works offline
