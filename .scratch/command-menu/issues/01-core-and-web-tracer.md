# 01: Core and web tracer: ⌘K finds and opens Items

Spec: ../spec.md
**ADRs:** ADR-0014, ADR-0017, ADR-0018

**Status:** done

**Blocked by:** None (can start immediately)

**What to build:** The new `penta-command-menu` crate (one deep module, see the spec) finds Items across Tasks (Title, Description; a new text search in `penta-tasks`), Notes (Title, Body), Bookmarks (Title, Site, Address, Article) and Drawings (name, passed in by the client), ranked: name matches, then text matches; current Context first, then most recently changed. Exposed through the wasm bindings. On the web, ⌘K (macOS) or Ctrl-K elsewhere opens a floating panel about 600 pt wide over a dimmed window; rows show the Context symbol, Title, a highlighted snippet, and for Tasks the Priority and Tags in their Tag Colors. Name matches show at once, text matches are added as the scan finishes, in slices that yield to input, cancelled by the next keystroke.

- [x] Rust tests through the Command Menu's interface: ranking groups, tie-breaks, every searched field, Drawing text not searched, case/accent folding, anywhere-in-a-word, UTF-16 snippets with non-ASCII text
- [x] Tasks' text search tested in `penta-tasks` beside the store tests
- [x] ⌘K / Ctrl-K opens the panel (preventDefault), again closes it; Escape and a click outside close it; it opens empty with the field focused
- [x] Arrow keys move the selection, the first row is selected, Return or a click opens the Item via the existing path routes
- [x] Results from an older query are never shown for a newer one; typing never waits on the scan
- [x] Rows have role combobox/listbox with aria-activedescendant, are read with kind and Title, and the result count is announced
- [x] Panel checked by eye in light and Dark mode under a Theme
- [x] make check passes
