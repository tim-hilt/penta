# 06: EPUBs are unzipped with our own inflate

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0009

**What to build:** `penta-base` decompresses raw DEFLATE, and Books reads EPUBs with it. Damaged or malicious Files are refused, never a crash or a memory explosion.

**Blocked by:** 01, 02

**Status:** ready-for-agent

- [ ] All block types, the full window and overlapping copies; table-driven Huffman decoding, fast enough to meet the benchmark, not a bit-by-bit loop
- [ ] The output limit holds before memory is allocated for more; a size claimed by the File is never trusted for a large allocation up front
- [ ] Over- and under-subscribed codes, invalid distances and lengths, truncation and trailing data are handled as errors or as today, and nothing panics: shown by tests with every truncation and seeded corruption of several streams
- [ ] Before the crate goes, output is compared with it over generated data of every kind; fixed compressed fixtures stay, and tests need no compressor
- [ ] `penta-books` no longer depends on `miniz_oxide`; it leaves the allowlist only once `ureq` is gone
- [ ] `make bench` shows no regression; `make sizes` is recorded under Comments and nothing grew; growth while `ureq` still links `miniz_oxide` is allowed and noted
- [ ] `make check` passes
