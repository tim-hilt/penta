# 17: Re-measure with cq and record the result

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** none

**What to build:** Check that the work paid off. Re-index with `cq` and compare with the spec's baseline (`bf7c5e5`): coupling between the wasm bindings and the web Core interface, and between the client Tasks models and the Tasks bindings, should have dropped well below 0.7. The removed functions should be gone from `cq functions`. Append the before and after numbers to the spec's Further Notes. Anything that didn't improve becomes a new issue in `.scratch/`.

**Blocked by:** 01–16

**Status:** ready-for-agent

- [ ] Before and after numbers for hotspots and coupling are appended to the spec
- [ ] `parseSvgPath` and `SVGPathData` are absent from `cq functions`
- [ ] Every metric that missed its target has a new issue filed
