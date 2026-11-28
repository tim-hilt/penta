# 08: Search and Article Search on Apple

Spec: .scratch/bookmarks/spec.md
**ADRs:** Bookmarks ADR-0002

**Status:** done

**Blocked by:** 03

**What to build:** `.searchable` on the Bookmarks list, placed as in `BooksView` and `NotesView`. Search finds Bookmarks by words in Title, Site, Address or Article, ignoring case and accents, matching substrings. Title matches come first, then newest Saved. Results show a snippet of where the words matched. In the Reader, Article Search finds text in the open Article, with Jumps between matches.

- [x] Store tests: case and accent folding, substrings, Markdown markers, ordering, snippet ranges with emoji; Article Search ranges in Reader offsets
- [x] Checked by eye on mac, ipad and iphone
- [x] `make check` passes
