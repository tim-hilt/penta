# 07: WebDAV listings are read with our own XML parser

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0009, ADR-0016

**What to build:** `penta-base` has a pull parser for XML, designed for both of its users: WebDAV listings here and EPUBs in the next ticket. Cloud Backing over WebDAV uses it on Apple platforms and on the web.

**Blocked by:** 01, 02

**Status:** ready-for-agent

- [ ] It yields start, end and empty elements, attributes, text, CDATA, character and entity references, comments, processing instructions and the XML declaration, borrowing from the input
- [ ] Its interface hides the syntax: callers don't deal with quotes, whitespace or positions, and errors say what is wrong and where
- [ ] DTDs are skipped, including an internal subset; no entity from one is expanded and nothing external is ever loaded
- [ ] Nesting is bounded without recursion, and nothing panics: shown by tests with every truncation and seeded corruption
- [ ] Listings from rclone, Nextcloud, Apache and nginx style answers, with different namespace prefixes, give the same blobs as `quick-xml` did; malformed answers fail as before
- [ ] `penta-cloud` no longer depends on `quick-xml`
- [ ] `make bench` shows no regression; `make sizes` is recorded under Comments and it may grow only by what the second parser costs until ticket 08
- [ ] `make check` passes
