# 12: Books core on `penta-base`

Spec: .scratch/contexts/spec.md
**ADRs:** ADR-0009

**Blocked by:** 11

**Status:** done

**What to build:** `penta-books` drops serde_json, sha2, base64, hex and getrandom, using `penta-base`'s JSON, SHA-256, base64 and random generator instead. Each remaining dependency (quick-xml, miniz_oxide, unicode-normalization) has a one-line reason in the manifest.

**Risky: extra testing.** Swapping the JSON layer can silently change what is read or written.

1. Before the swap, add round-trip tests on every JSON shape the crate reads or writes (Markup, Reading Progress, preferences, EPUB metadata), capturing today's output bytes as fixtures.
2. Assert the same bytes and values after the swap.
3. Cover SHA-256 against known test vectors and against the hashes of the test PDFs and EPUBs produced before the swap.

- [x] serde_json, sha2, base64, hex and getrandom are gone from every first-party manifest (they remain in `Cargo.lock` only as transitive dependencies of ureq, uniffi and other third-party crates; sha2 and hex are gone entirely)
- [x] Remaining dependencies each carry a reason in the manifest
- [x] JSON round-trip fixtures and SHA-256 vectors pass before and after
- [x] All `penta-books` tests pass
