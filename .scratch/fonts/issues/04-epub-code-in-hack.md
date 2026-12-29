# 04: Code in EPUBs in Hack where the book names no font

Spec: .scratch/fonts/spec.md
**ADRs:** ADR-0048, Books ADR-0005, Books ADR-0006

**Blocked by:** 01

**Status:** in-review

**What to build:** In the Reader, code in an EPUB is set in Hack where the book names no font for it, or only the generic `monospace`. Every font a book does name is kept, monospaced or not, and so are its sizes, weights and colors.

Each chapter gets a Hack font face from the book's scheme handler, under a path no file of a book can have. The defaults for `pre`, `code`, `kbd`, `samp` and `tt` have zero specificity and come before the book's styles. In the book's own styles the generic `monospace` becomes Hack, falling back to `monospace`.

- [x] Code without any font is in Hack
- [x] `font-family: monospace` is in Hack, in style sheets, style elements and inline styles, on any element, also through the `font` shorthand
- [x] A named font the device has before `monospace` wins; so does a font embedded in the book
- [x] A list whose named fonts are all missing falls through to Hack
- [x] Text has the size it would have without Hack, including the smaller size WebKit gives text in just `monospace`
- [x] Text that isn't code is untouched
- [x] Reading Progress, Highlights and Comments stay at their words: the DOM's text doesn't change
- [x] A late loading font doesn't move the reader's place
- [x] Reader view tests with a test EPUB for each case
- [x] The comments that say the book's own CSS is kept are brought up to date
