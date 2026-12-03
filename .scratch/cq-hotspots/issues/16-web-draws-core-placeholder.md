# 16: The web app draws the core's image placeholder

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** Drawings ADR-0008

**What to build:** Point 6, web. The web Canvas draws the placeholder fills from Geometry, as the Apple apps do since 15, and its SVG path parser and placeholder port are deleted. Users see the same placeholder as before.

**Blocked by:** 15

**Status:** ready-for-agent

- [ ] `ImageRendering.browser.test.ts` and `CanvasReference.browser.test.ts` pass without re-recording
- [ ] `parseSvgPath` and the TS placeholder port are gone, along with their unit tests
- [ ] The production `.wasm` grows by no more than the two icon paths (measure with `make web-wasm`)
- [ ] `make check` passes
