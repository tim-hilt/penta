# 05: Search and Books fold accents with our own Unicode tables

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0017

**What to build:** `penta-base` decomposes text canonically and knows combining marks. Search, Book Search and the order of the Library use it, with the same results as today in every script.

**Blocked by:** 01, 02

**Status:** in-review

- [x] Full canonical decomposition: recursive mappings, algorithmic Hangul and canonical ordering of combining marks, lazily over an iterator, without allocating for ordinary text
- [x] A committed script generates the compact tables from the Unicode Character Database, at the version of the replaced crate; running it again changes nothing
- [x] Before the crate goes, a test compares every code point and many seeded random sequences with it; afterwards the relevant part of Unicode's own normalization test data stays as the test
- [x] ASCII takes a fast path; lookups need no more than a few table reads
- [x] `unicode-normalization` and the crates only it needs are gone from `Cargo.lock` and the allowlist, and the per-crate checks of `make lint` say so
- [x] `make bench` shows no regression; `make sizes` is recorded under Comments and nothing grew
- [x] `make check` passes

## Comments

- Tables: two stages (64 code points per block) over the Unicode 18.0.0 UCD; `scripts/unicode-tables.py` (`make unicode-tables`) writes them and the NFD extract of `NormalizationTest.txt`, byte-identical on a rerun.
- Before the crate went, every code point and 300,000 seeded random sequences matched `unicode-normalization` (the throwaway test is gone); `nfd-tests.txt` stays as the test.
- `make bench` (books), best of 5, crate then own: Library of 500 EPUBs 16.7 ms then 17.4 ms; Book Search 62.2 ms then 62.2 ms.
- `make sizes` (bytes; baseline in `docs/performance-benchmarks.md` in brackets): Mac executable 6,864,168 (6,930,232); Mac Share extension 1,045,032 (1,045,032); iOS executable 6,839,760 (6,905,440); iOS Share extension 1,042,064 (1,042,064); `.ipa` 4,073,909 (4,120,342); `.wasm` 1,690,894 raw, 555,132 gzipped (1,760,257; 600,982); JavaScript 396,928 (396,928). Nothing grew.
