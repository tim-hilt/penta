# 07: WebDAV listings are read with our own XML parser

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0009, ADR-0016

**What to build:** `penta-base` has a pull parser for XML, designed for both of its users: WebDAV listings here and EPUBs in the next ticket. Cloud Backing over WebDAV uses it on Apple platforms and on the web.

**Blocked by:** 01, 02

**Status:** in-review

- [x] It yields start, end and empty elements, attributes, text, CDATA, character and entity references, comments, processing instructions and the XML declaration, borrowing from the input
- [x] Its interface hides the syntax: callers don't deal with quotes, whitespace or positions, and errors say what is wrong and where
- [x] DTDs are skipped, including an internal subset; no entity from one is expanded and nothing external is ever loaded
- [x] Nesting is bounded without recursion, and nothing panics: shown by tests with every truncation and seeded corruption
- [x] Listings from rclone, Nextcloud, Apache and nginx style answers, with different namespace prefixes, give the same blobs as `quick-xml` did; malformed answers fail as before
- [x] `penta-cloud` no longer depends on `quick-xml`
- [x] `make bench` shows no regression; `make sizes` is recorded under Comments and it may grow only by what the second parser costs until ticket 08
- [x] `make check` passes

## Comments

- `penta_base::xml::Reader` is an `Iterator` of `Result<Event, Error>`; `Event` has `Declaration`, `Start`, `End`, `Empty`, `Text`, `CData`, `Char` (character references and the five predefined entities, resolved), `Entity` (any other, never expanded), `Comment`, `ProcessingInstruction`. Elements give `name.local()`/`qualified()` and unescaped `attributes()`. `Error` has message, line and column. Depth limit 256 (`MAX_DEPTH`), kept in a `Vec`. It is stricter than `quick-xml` in one way: an element still open at the end is an error (a truncated answer no longer lists a part).
- Tests: every event kind, DTD with internal subset and unexpanded entities, 22 error messages with positions, depth, every truncation and 3,000 seeded corruptions per document. WebDAV: rclone, Nextcloud, Apache and nginx styled listings give the same blobs; malformed answers fail with line and column.
- `make bench` (cloud), best of 5: WebDAV listing of 5,000 files 11 ms (baseline) then 7.6 ms.
- `make sizes` (bytes; ticket 06's in brackets): Mac executable 6,864,072 (6,880,680); Mac Share extension 1,045,032 (1,045,032); iOS executable 6,839,664 (6,856,192); iOS Share extension 1,042,064 (1,042,064); `.ipa` 4,079,341 (4,080,844); `.wasm` 1,667,681 raw, 547,044 gzipped (1,689,033; 554,780); JavaScript 396,928 (396,928). Nothing grew. `quick-xml` stays in the allowlist until ticket 08: `penta-books` still uses it.
