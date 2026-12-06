# 11: Search on Apple

Spec: .scratch/notes/spec.md
**ADRs:** none

**Status:** in-review

**Blocked by:** 06

**What to build:** Search finds Notes in any Folder by words in their Title or Body, ignoring case and accents, matching inside words and in the raw text. Title matches come first, then Body matches, each newest first; each result shows its Folder and a snippet. On Mac and iPad the field is in the Notes list's toolbar; on iPhone a magnifying glass at the top right opens it above the keyboard, as in Books. Results update as typed; "No Results for …" when none; a result opens its Note.

- [x] Store tests: case and accent folding, substrings, `**word**` found by `word`, ordering, snippet ranges in UTF-16 with emoji
- [x] UniFFI exposes Search
- [x] `NotesModelTests` for Search
- [ ] Checked by eye on mac, ipad, iphone (ipad, iphone done; mac blocked by a locked screen)
- [x] `make check` passes

**Implementation notes:**
- Core: `crates/notes/src/search.rs` (matching, snippets) and `Notes::search`; adds `unicode-normalization` to `penta-notes` (Makefile dependency check and ADR-0017 amended).
- Eye check: ipad and iphone done (search shows top right on iPad, in the pushed Notes list on iPhone). Mac not checked: the screen was locked; check by eye.
- A blank query finds nothing; the query is trimmed. A Title-only match's snippet is the Body's start with an empty range.
