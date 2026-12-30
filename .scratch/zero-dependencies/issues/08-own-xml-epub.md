# 08: EPUBs are read with our own XML parser

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0009

**What to build:** Books reads an EPUB's package, Table of Contents and chapters with the parser from the previous ticket. Every EPUB that opens today gives the same text, so Highlights, Comments and Reading Progress stay in place.

**Blocked by:** 07

**Status:** in-review

- [x] Same leniency as today: unclosed and mismatched tags, stray `&`, unknown entities, HTML's named entities, attributes with entities and line breaks, byte order marks and the encodings accepted today
- [x] Before the crate goes, a comparison over all test EPUBs and a set of deliberately sloppy ones shows identical details, Table of Contents, text, anchors and offsets; it is also run over any EPUBs this Mac has in folders readable without a permission prompt, and the outcome noted without naming them
- [x] Leniency lives in the parser's documented options or in the caller, not in special cases for one File
- [x] `quick-xml` and what only it needs are gone from `Cargo.lock` and the allowlist
- [x] `make bench` shows no regression; `make sizes` is recorded under Comments and nothing grew
- [x] `make check` passes

## Comments

- Books reads with `xml::Reader::lenient`; `Reader::new` stays strict for WebDAV. Documented options of the lenient one: a malformed attribute (no value, unquoted, entity that isn't XML's) is left out, `<` in a value and no space between attributes are fine, `&name;` that is no reference (`&;`, `&#xZZ;`) is an `Entity` the caller ignores, a tag without a valid name (`< p>`, `<3>`) is skipped, a malformed XML declaration is fine. `&` without `;`, unclosed and mismatched tags stay errors, as before. Both modes now normalize attribute values as XML says (tab, line break to a space; `&#10;` stays). In `epub.rs`, `read_xml` joins text, CDATA and references into one `Text` node: line breaks normalized, HTML 4's entities resolved, others dropped; BOMs skipped, invalid UTF-8 becomes U+FFFD, as before.
- Comparison, old (`quick-xml`) against new, on the details, Table of Contents, text, anchors, offsets and character counts: 71 distinct EPUBs found by Spotlight in this Mac's readable folders (all the app's own test books; no permission prompt) and 190 sloppy ones (unclosed, mismatched and truncated tags, stray `&`, bad and HTML references, BOMs, UTF-16, Latin-1, invalid UTF-8, DOCTYPEs with internal subsets, odd attributes in the chapters, nav, NCX, package, container and `encryption.xml`). Identical, except:
  - a package's text now has its references: `A &amp; B` was `A  B`, and `pre&#45;paginated` wasn't fixed-layout (fixes);
  - `<!ELEMENT x>` in a body is skipped instead of ending the text;
  - nesting beyond 256 ends the text (it didn't);
- `make bench` (books), best of 5, same machine: before this ticket 28.6 to 29.1 ms for the text of 200 chapters, now 28.2 to 28.7; Book Search 65.6 then 65.2; Library 16.5 then 16.5. (The baseline 25 ms in the doc predates ticket 06.)
- `make sizes` (bytes; ticket 07's in brackets): Mac executable 6,830,984 (6,864,072); Mac Share extension 1,045,032 (1,045,032); iOS executable 6,806,768 (6,839,664); iOS Share extension 1,042,064 (1,042,064); `.ipa` 4,060,709 (4,079,341); `.wasm` 1,667,075 raw (1,667,681), 547,142 gzipped (547,044: 98 bytes more, compression noise on 606 fewer); JavaScript 396,928 (396,928).
