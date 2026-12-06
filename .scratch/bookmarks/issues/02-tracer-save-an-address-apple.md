# 02: Tracer bullet: Save an Address on Apple

Spec: .scratch/bookmarks/spec.md
**ADRs:** ADR-0017, ADR-0019, ADR-0020, ADR-0029, ADR-0030, Bookmarks ADR-0001, Bookmarks ADR-0002

**Status:** done

**Blocked by:** None (can start immediately)

**What to build:** A new `penta-bookmarks` crate and its UniFFI bindings. The Bookmarks tab replaces "Coming soon" with:
- an empty state saying how to Save a first page
- an Add button that opens a Save sheet for an Address; the app downloads the page (`URLSession`) and its Cover, and the core extracts the details (Title from `<title>`, Open Graph, `<meta>` or JSON-LD; Site; Cover; Excerpt; Author; Published)
- a Save sheet where the Title can be renamed before Saving
- a list newest Saved first; rows show Cover, Title and Site
- tap → Open Page in the system browser
- swipe left or the context menu → Delete, always confirmed

Before Saving, the Address is normalised (tracking parameters and `#` part stripped; scheme and host lowercased). Saving a normalised Address that is already Saved opens that Bookmark instead. Offline, or when the download fails, the Bookmark is Saved with its Address only, the Address as Title, and the reason shown. A PDF or EPUB Address is Saved without an Article. No Article yet anywhere.

- [x] Core tests: detail extraction from fixtures (Open Graph, `<meta>`, JSON-LD, missing metadata falling back, broken markup)
- [x] Core tests: Address normalisation, including parameters that must be kept
- [x] Store tests on a temporary folder: Save, duplicate Address, list order, Delete taking the Cover
- [x] Files are `Bookmarks/<id>.md` with the front matter of Bookmarks ADR-0002 and the Cover beside it
- [x] `BookmarksModelTests` show the view calling the store
- [x] `make screenshot SCREEN=bookmarks` added; checked on mac, ipad and iphone in light and Dark mode (Dark through the app's own Appearance: launch argument `-appearance dark`)
- [x] `make check` passes
