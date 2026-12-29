# 05: Search and Books fold accents with our own Unicode tables

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0017

**What to build:** `penta-base` decomposes text canonically and knows combining marks. Search, Book Search and the order of the Library use it, with the same results as today in every script.

**Blocked by:** 01, 02

**Status:** ready-for-agent

- [ ] Full canonical decomposition: recursive mappings, algorithmic Hangul and canonical ordering of combining marks, lazily over an iterator, without allocating for ordinary text
- [ ] A committed script generates the compact tables from the Unicode Character Database, at the version of the replaced crate; running it again changes nothing
- [ ] Before the crate goes, a test compares every code point and many seeded random sequences with it; afterwards the relevant part of Unicode's own normalization test data stays as the test
- [ ] ASCII takes a fast path; lookups need no more than a few table reads
- [ ] `unicode-normalization` and the crates only it needs are gone from `Cargo.lock` and the allowlist, and the per-crate checks of `make lint` say so
- [ ] `make bench` shows no regression; `make sizes` is recorded under Comments and nothing grew
- [ ] `make check` passes
