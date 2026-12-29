# 08: EPUBs are read with our own XML parser

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0009

**What to build:** Books reads an EPUB's package, Table of Contents and chapters with the parser from the previous ticket. Every EPUB that opens today gives the same text, so Highlights, Comments and Reading Progress stay in place.

**Blocked by:** 07

**Status:** ready-for-agent

- [ ] Same leniency as today: unclosed and mismatched tags, stray `&`, unknown entities, HTML's named entities, attributes with entities and line breaks, byte order marks and the encodings accepted today
- [ ] Before the crate goes, a comparison over all test EPUBs and a set of deliberately sloppy ones shows identical details, Table of Contents, text, anchors and offsets; it is also run over any EPUBs this Mac has in folders readable without a permission prompt, and the outcome noted without naming them
- [ ] Leniency lives in the parser's documented options or in the caller, not in special cases for one File
- [ ] `quick-xml` and what only it needs are gone from `Cargo.lock` and the allowlist
- [ ] `make bench` shows no regression; `make sizes` is recorded under Comments and nothing grew
- [ ] `make check` passes
