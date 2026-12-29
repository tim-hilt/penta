# 06: EPUBs are unzipped with our own inflate

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0009

**What to build:** `penta-base` decompresses raw DEFLATE, and Books reads EPUBs with it. Damaged or malicious Files are refused, never a crash or a memory explosion.

**Blocked by:** 01, 02

**Status:** in-review

- [x] All block types, the full window and overlapping copies; table-driven Huffman decoding, fast enough to meet the benchmark, not a bit-by-bit loop
- [x] The output limit holds before memory is allocated for more; a size claimed by the File is never trusted for a large allocation up front
- [x] Over- and under-subscribed codes, invalid distances and lengths, truncation and trailing data are handled as errors or as today, and nothing panics: shown by tests with every truncation and seeded corruption of several streams
- [x] Before the crate goes, output is compared with it over generated data of every kind; fixed compressed fixtures stay, and tests need no compressor
- [x] `penta-books` no longer depends on `miniz_oxide`; it leaves the allowlist only once `ureq` is gone
- [x] `make bench` shows no regression; `make sizes` is recorded under Comments and nothing grew; growth while `ureq` still links `miniz_oxide` is allowed and noted
- [x] `make check` passes

## Comments

- `penta_base::inflate::inflate(data, limit)`: 10-bit lookup table per code, longer codes walked canonically; output in a zero-filled buffer that doubles up to `limit` (first guess: 3x the input, at most 1 MiB). Data after the last block is ignored, as before.
- Before the crate went, 550 generated streams (empty, zeros, random, skewed, runs, far matches; levels 0-10) matched `miniz_oxide`, and one byte less of limit failed each (the throwaway test is gone). Fixtures made once with zlib stay in `crates/base/src/inflate/fixtures.rs`. EPUB fixtures and the benchmark are now compressed by a small test-only fixed-code compressor in `epub.rs`, so tests need no compressor; the benchmark's EPUB is therefore a different file than the baseline's.
- `make bench` (books) on the baseline's own streams, crate then own, best of 5: text of 200 chapters 25.0 ms then 25.1-25.7 ms; Book Search 62 ms then 62 ms. On the new generated EPUB: text 28.9 ms, Book Search 65-66 ms, Library 16.9 ms, open 0.23 ms (the new baseline; the data differs).
- `make sizes` (bytes; baseline in brackets): Mac executable 6,880,680 (6,930,232); Mac Share extension 1,045,032 (1,045,032); iOS executable 6,856,192 (6,905,440); iOS Share extension 1,042,064 (1,042,064); `.ipa` 4,080,844 (4,120,342); `.wasm` 1,689,033 raw, 554,780 gzipped (1,760,257; 600,982); JavaScript 396,928 (396,928). Nothing grew. `miniz_oxide` stays in the allowlist: `ureq` still links it.
