# 06: Rows preview the Description's first text line

Spec: .scratch/markdown/spec.md
**ADRs:** ADR-0028

**Status:** done

**Blocked by:** 01

**What to build:** Core **row preview**: the first text line with Inline formatting spans, block markers stripped, Image-only and empty lines skipped. Apple and web rows render it in place of the raw first line.

- [x] Core tests: `# x`, `- x`, `3. x`, `> x`, a leading Image, an empty Description
- [x] Apple and web rows use it
- [x] `make check` passes
