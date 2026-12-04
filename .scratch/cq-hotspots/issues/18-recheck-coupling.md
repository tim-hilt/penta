# 18: Re-check coupling once new commits exist

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** none

**What to build:** Coupling over all history stayed at 0.72 / 0.72 / 0.64 (target: well below 0.7), because it counts old shared commits. Re-run `cq coupling --since <day after 66eef8b>` after a few weeks of ordinary work. If wasm `lib.rs`/`Core.ts` or the Tasks models/bindings still change together above 0.7, find out why.

**Blocked by:** none

**Status:** needs-triage

- [ ] Windowed coupling recorded in the spec
