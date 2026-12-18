# Bookmarks: Saved web pages, some with an Article to read and mark up

Status: ready-for-agent
**ADRs:** ADR-0014, ADR-0017, ADR-0018, ADR-0019, ADR-0020, ADR-0023, ADR-0028, ADR-0029, ADR-0030, ADR-0033, Books ADR-0006, Bookmarks ADR-0001, Bookmarks ADR-0002

## Problem Statement

The Bookmarks Context is a "Coming soon" placeholder. The user keeps web pages in raindrop.io or clips them into Obsidian, apart from their Tasks, Notes, Drawings and Books, without the app's Tags, Markup or Cloud Backing. Some pages they only want not to forget. Others they want to read later, mark up as they do Books, and still have when the site has changed, moved behind a paywall or vanished. They want the page's text, not a pixel copy of the site, and they want to Save from wherever they are: Safari on iPhone, iPad and Mac, or the web app.

## Solution

- **Save** a web page as a **Bookmark**: its **Address** and details (Title, Site, Cover, Excerpt, Author, Published, Saved), and, if the page reads like an article, its **Article**: the readable text and images as Markdown, without menus, ads or layout.
- The app decides whether the page has an Article; the Save sheet shows it and lets the user flip it. A Bookmark without one is simply kept so as not to be forgotten.
- An Article is someone else's writing: never edited and never fetched again. It can only be **Added** to a Bookmark without one, or **Dropped** with its Markup.
- Save from the Share sheet (iOS, iPadOS, macOS), by pasting an Address in the app, in the web app, or with a bookmarklet from any desktop browser tab. A page shared from a browser is Saved as the user sees it, logins included; a pasted Address is downloaded.
- Bookmarks are organised by **Tags** only, listed newest Saved first, and found by **Search**.
- Tapping a Bookmark opens its Article in the **Reader**, or the page in the browser (**Open Page**) when it has none. Swipe right → Edit opens **Bookmark Details**; swipe left Deletes.
- The Reader shows the Article in the app's own Markdown styling, keeps **Reading Progress**, takes **Markup** (Highlights and Comments in the Highlight Colors shared with Books), has Immersive Mode and **Article Search**.
- Cloud Backing Syncs Bookmarks, their images, Markup and Reading Progress.

## User Stories

### Saving

1. As a user, I want to Save the page I'm reading in Safari through the Share sheet, so that keeping it is two taps away.
2. As a user, I want to Save from the Share sheet without the app opening, so that I stay where I was reading.
3. As a Mac user, I want to Save from Safari's Share menu, so that saving works the same on every Device.
4. As a user, I want to paste or type an Address in the app to Save it, so that I can Save a page I got from somewhere other than a browser.
5. As a web app user, I want to paste an Address to Save it, so that I can Save where the native app isn't installed.
6. As a desktop browser user, I want a bookmarklet that Saves the open tab into the web app, so that I can Save pages behind a login from any browser.
7. As a user, I want a page shared from a browser Saved as I see it there, so that pages behind my logins or paywalls I pay for keep their Article.
8. As a user, I want a pasted Address downloaded fresh, so that I can Save a page I don't have open.
9. As a user, I want the Save sheet to show the Title, Tags and whether an Article will be kept, so that I see what I'm Saving before I Save it.
10. As a user, I want the app to decide whether a page has an Article, so that article pages are kept to read and other pages only as Bookmarks without my thinking about it.
11. As a user, I want to flip that decision in the Save sheet, so that I can keep a page's text the app judged no article, or skip text I don't want.
12. As a user, I want to rename the Title in the Save sheet, so that the Bookmark is named as I'll look for it.
13. As a user, I want to put Tags on a Bookmark in the Save sheet, with suggestions from my existing Tags, so that it's organised from the start.
14. As a user, I want Saving an Address I already Saved to show the existing Bookmark instead of making a second one, so that my Bookmarks have no duplicates.
15. As a user, I want two Addresses that differ only by tracking parameters or a `#` part to count as the same, so that a page shared from different places isn't Saved twice.
16. As a user, I want Saving an already Saved Address that has no Article to offer Add Article, so that I can still get its text.
17. As a user, I want to Save a page while offline from the Share sheet with its Article, since my browser already has the page, so that a flight doesn't stop me.
18. As a user, I want a pasted Address Saved while offline kept with its Address only and the Address as its Title, so that I don't lose it, and can Add Article later.
19. As a user, I want a page that fails to download Saved without an Article, with the reason shown, so that the Bookmark is kept anyway.
20. As a user, I want an Address to a PDF or EPUB Saved as a Bookmark without an Article, so that I can Import it into Books myself if I want to read it there. A PDF shared from the Share sheet is Imported as a Book instead and opens in the Reader.
21. As a user, I want the Article's images and the Cover downloaded with the Bookmark, so that it is complete offline and after the site is gone.
22. As a user, I want a Bookmark without an Article to keep its Cover too, so that the list looks complete offline.
23. As a user, I want an image that fails to download left out without failing the Save, so that one broken image doesn't cost me the Article.
24. As a user, I want videos, embeds and iframes replaced by a link where they stood, so that I know something was there and can open it.
25. As a user, I want the Site, Author, Published date and Excerpt taken from the page, so that I can tell Bookmarks apart without opening them.
26. As a user, I want a Saving progress shown when a page and its images take a while, so that I know the app is working.

### Articles

27. As a user, I want an Article to hold the page's main text with its headings, paragraphs, lists, quotes, links, code and images, so that it reads like the original without its clutter.
28. As a user, I want menus, ads, comment sections, cookie banners and footers left out, so that only the writing remains.
29. As a user, I want tables flattened to readable lines, so that their content isn't lost even though the Reader doesn't draw tables.
30. As a user, I want an Article never to change after it is kept, so that my Highlights always stay where I put them.
31. As a user, I want to Add Article to a Bookmark without one, from the page as it is now, so that I can read a page I first only bookmarked.
32. As a user, I want to Drop Article from a Bookmark after confirming, losing its Markup and Reading Progress but keeping the Bookmark, so that I can free space or turn it into a plain Bookmark.
33. As a user, I want the Article kept as Markdown in a file I can open in Finder, Files or Obsidian, so that my reading isn't locked into the app.

### The list

34. As a user, I want my Bookmarks listed newest Saved first, so that what I just Saved is at the top.
35. As a user, I want each row to show the Cover, Title, Site and Tags, so that I recognise the Bookmark.
36. As a user, I want each row to show whether it has an Article and its Reading Progress, so that I see what's left to read.
37. As a user, I want tapping a Bookmark with an Article to open it in the Reader, so that reading is one tap.
38. As a user, I want tapping a Bookmark without an Article to Open Page in the browser, so that it behaves like a bookmark.
39. As a user, I want swiping right on a row to reveal Edit, which opens Bookmark Details, so that I can change it without reading it.
40. As a user, I want swiping left on a row to Delete it after confirming, so that cleaning up is quick but never accidental.
41. As a Mac or web user, I want the same actions in a row's context menu, so that I don't need swipes.
42. As a user, I want an empty Bookmarks Context to tell me how to Save my first page, so that I know where to start.
43. As a user, I want an "Add" button in the list that opens the Save sheet for an Address, so that pasting has an obvious place.

### Bookmark Details

44. As a user, I want Bookmark Details to show the Cover, Title, Tags, Site, Address, Author, Published, Saved, Excerpt and, with an Article, Reading Progress, so that I see everything kept about it.
45. As a user, I want to rename a Bookmark's Title in Bookmark Details, so that it's named as I think of it.
46. As a user, I want to add and Remove Tags in Bookmark Details, so that I can reorganise later.
47. As a user, I want Read, Open Page, Add Article or Drop Article, and Delete in Bookmark Details, so that every action on a Bookmark is in one place.
48. As a user, I want the Address, Site, Author, Published and Excerpt shown as found, never edited, so that they say where the page came from.
49. As a user, I want Bookmark Details as a sheet on iPhone and in the native layout on iPad and Mac, so that it feels like the rest of the app.

### Reader

50. As a user, I want the Reader to show the Article in the app's own text styling, following Appearance, so that every Article reads the same, in light and Dark mode.
51. As a user, I want the Article's images shown inline from the kept files, so that I read it offline.
52. As a user, I want the Reader to open where I left off, so that I continue reading.
53. As a user, I want Reading Progress to move back if I scroll back and leave there, so that it is where I left off, as in Books.
54. As a user, I want Last Read kept per Bookmark, so that I know when I last read it.
55. As a user, I want to select text and Highlight it in a Highlight Color, so that I mark what matters.
56. As a user, I want a Highlight to span paragraphs, so that I can mark a whole passage.
57. As a user, I want to change a Highlight's color or delete it, so that I can correct my Markup.
58. As a user, I want to write a Comment on a Highlight, so that I can say why it matters.
59. As a user, I want to put a Comment on a spot in the Article, so that I can react to something without highlighting it.
60. As a user, I want the same Highlight Colors, Custom Colors and Default Highlight Color as in Books, so that one palette means the same everywhere.
61. As a user, I want a Custom Color added in Books to appear in Bookmarks and the other way around, so that I manage one palette.
62. As a user, I want Immersive Mode in the Reader, so that only the Article is left on screen.
63. As a user, I want Article Search to find text in the open Article and Jump between matches, so that I find a passage again.
64. As a user, I want links in the Article to open in the browser, so that I can follow references.
65. As a user, I want Open Page from the Reader, so that I can see the original page when the Article lost something.
66. As a user, I want Bookmark Details reachable from the Reader, so that I can Tag what I'm reading.

### Search and Tags

67. As a user, I want Search to find Bookmarks by words in their Title, Site, Address or Article, so that I find a page by anything I remember of it.
68. As a user, I want Search to ignore case and accents, so that I needn't type exactly.
69. As a user, I want Title matches listed first, so that the Bookmark named after my words is on top.
70. As a user, I want a snippet of where the words matched, so that I see why a Bookmark was found.
71. As a user, I want to narrow the list to Bookmarks carrying a Tag, so that I see one topic at a time.
72. As a user, I want Bookmarks' Tags to be the same app-wide Tags, with their Tag Colors, as on Tasks, so that one Tag organises everything.
73. As a user, I want Deleting a Tag in Settings to Remove it from my Bookmarks too, so that Tags behave the same everywhere.

### Links

74. As a user, I want `penta://bookmarks/<id>` to open the Bookmark's Details, so that a Link reaches the Bookmark itself.
75. As a web app user, I want `/bookmarks/<id>` to open the same, so that addresses match the Apple links.
76. As a user, I want a Link to a Deleted Bookmark to leave the Bookmarks list shown, so that it fails gently, as other Links do.

### Delete

77. As a user, I want Delete to always ask for confirmation, so that I never lose a Bookmark by accident.
78. As a user, I want Delete to take the Bookmark's Article, images, Markup and Reading Progress with it on every Device, so that nothing is left behind.
79. As a user, I want Drop Article to always ask for confirmation, so that I never lose Markup by accident.

### Sync

80. As a user, I want Bookmarks with their Articles, images, Covers, Markup and Reading Progress on every Device with Cloud Backing, so that I read and mark up anywhere.
81. As a user, I want a Highlight made on one Device and a Comment made on another to both be kept, so that Markup never overwrites Markup.
82. As a user, I want a Title renamed on one Device and Tags changed on another to both be kept, so that edits don't undo each other.
83. As a user, I want the same Address Saved on two Devices before they Synced to end up as one Bookmark, so that Sync doesn't make duplicates.
84. As a user, I want a Delete to win over edits made elsewhere at the same time, so that a Deleted Bookmark stays Deleted.
85. As a user, I want Drop Article to win over Markup added elsewhere at the same time, so that a dropped Article doesn't come back.
86. As a user, I want Reading Progress to follow my most recent reading across Devices, so that I continue where I last read.
87. As a user, I want the Highlight Colors palette to Sync once for Books and Bookmarks, so that one palette is shared on every Device.
88. As a user, I want Bookmarks files kept in a `Bookmarks` folder beside the other Contexts with the Cloud Provider, so that my cloud storage stays orderly.
89. As a user, I want Drawings, Tasks, Notes and Books to Sync as before, so that Bookmarks changes nothing for them.

### Security of the web app's server

90. As the owner of the web app's server, I want its page download to refuse anything but `http` and `https`, so that it can't read files or other protocols.
91. As the owner, I want it to refuse private and LAN addresses, after every redirect too, so that nobody reaches my home network through it.
92. As the owner, I want it to cap a download's size and time, so that it can't be used to exhaust the Pi.
93. As the owner, I want it to refuse anything but HTML and images, so that it isn't a general-purpose proxy.

## Implementation Decisions

- **`penta-bookmarks`, a new Context crate** over `penta-base` (ADR-0017), with no other dependencies (bar any shared Markup crate below). Its store works on a Bookmarks root through the same file-access seam as the Notes and Tasks stores. Its interface:
  - **extract** (Bookmarks ADR-0001): a page's HTML and Address in; out come the details (Title, Site, Cover address, Excerpt, Author, Published), whether the page reads like an article, the Article as Markdown (if any) and the addresses of the images it uses. It is pure: no network, no files.
  - **Save**: the details, the user's Title and Tags, the chosen Article or none, and the downloaded image bytes (Cover included) in; out a new Bookmark, or the existing one if its Address is Saved already. It rewrites image references in the Article to the kept files and drops those that weren't downloaded.
  - **normalise an Address**: strip `utm_*` and other known tracking parameters and the `#` part; lowercase the scheme and host. Used for duplicates in Save and in the Sync merge.
  - **list**: rows newest Saved first, with Item ID, Title, Site, Cover file, Tags, whether there is an Article, and Reading Progress as a percentage; optionally narrowed to a Tag.
  - **read a Bookmark** (details, Tags, Article) and **edit** its Title and Tags.
  - **Add Article** (as extract plus Save for an existing Bookmark without one), **Drop Article**, **Delete**.
  - **Search**: as Notes' Search (case and accent folding, substrings in raw text, snippet with the match's range), over Title, Site, Address and Article; Title matches first, then newest Saved.
  - **Article Search**: matches in one Article as ranges in the Reader's offsets.
  - **Markup and Reading Progress**: add, recolor and delete Highlights, write and delete Comments on Highlights and spots, read them all; set and read Reading Progress and Last Read.
- **Extraction** is hand-written: an HTML tokenizer tolerant of broken markup, Readability-style scoring of blocks by text density, link density and class/id hints, metadata from `<title>`, Open Graph, `<meta>` and JSON-LD, and conversion to ADR-0028's Markdown subset. Headings below `###` become `###`; tables become one line per row with cells separated; videos, embeds and iframes become a link where they stood. "Reads like an article" is a threshold on the main text's length and density.
- **File format** (Bookmarks ADR-0002): `Bookmarks/<id>.md`, front matter `id`, `address`, `title`, `site`, `cover`, `excerpt`, `author`, `published`, `saved`, `tags` through `penta-base`'s front matter; the Article as the body. Images (Cover included) beside it as `<random-id>.<ext>` (ADR-0029). Markup, Reading Progress and Last Read in a state file per Bookmark beside it, its name ending in `.json`, as Books' state. A Bookmark without an Article has an empty body.
- **Markup anchors** are UTF-16 offsets into the Article's Markdown as stored, start and end, with the quoted text as fallback, as for EPUBs (Books ADR-0006). Reading Progress is one offset; its percentage is offset over length.
- **Shared Markup**: the Markup model (Highlights, Comments, colors), its JSON and its merge, and the Highlight Colors preferences move out of `penta-books` into one place both Contexts use, either `penta-base` or a small shared crate, whichever keeps `penta-drawing`'s dependencies as they are. The palette moves from the Books folder to its own Synced file beside the Context folders, like `Tags/tags.json` (ADR-0023). A one-off migration carries the existing Books palette over. Books keeps its PDF and EPUB anchors.
- **Tags**: Bookmarks carry Tags in their front matter. Adding a Tag registers it in `Tags/tags.json`, and Deleting a Tag in Settings also Removes it from Bookmarks (ADR-0023).
- **The Bookmarks merge hook** in `penta-cloud`, over a `Bookmarks` Context folder (ADR-0020):
  - `.md` files merge per field: Title and Tags take the side changed since the base, or the newer change; the Article is never edited, so either side's body is the same, except that Drop Article wins over a body on the other side.
  - State files merge as Books' do (per Highlight and Comment, with deletions recorded).
  - Images transfer unmerged.
  - Two Bookmarks with the same normalised Address but different Item IDs, created on two Devices before Syncing, merge into the older one: Tags united, Markup united, the Article kept from whichever has one.
- **Clients fetch, the core decides**:
  - **Apple**: `URLSession` downloads pasted Addresses and images. The Share extension (iOS, iPadOS, macOS) gets the page's live HTML from Safari through a JavaScript preprocessing file and Saves through the core without opening the app, within the extension's memory limit.
  - **Web**: pasted Addresses and images go through the CGI script (ADR-0033) at a path on the web app's own origin. The bookmarklet opens the web app at a Save route and hands it the tab's HTML and Address by `postMessage`; the web app accepts only that one message shape.
- **The CGI script** in the Docker image, run by BusyBox `httpd`, downloads with BusyBox `wget`. It checks the scheme, resolves the host and refuses private, loopback, link-local and LAN ranges (IPv4 and IPv6), follows redirects itself so each hop is checked, caps size and time, and passes only HTML and image content types.
- **Bindings**: the Bookmarks store, extraction, Search and Markup are exposed in `penta-bindings` (UniFFI) and the hand-written wasm bindings (ADR-0014). The web keeps `Bookmarks/` in the Origin Private File System.
- **Reader**: the Article is shown read-only with the Markdown styled ranges from `penta-base` (ADR-0028), markers hidden throughout. Highlights are drawn as background ranges over the offsets. On Apple, a non-editable TextKit 2 text view reusing the Books Reader's Highlight popover, Highlight Color grid and Comment editor. On the web, a read-only view built like `DescriptionField`'s rendering.
- **Apple**: a `BookmarksView` replaces the Bookmarks placeholder: a list with swipe actions (right: Edit; left: Delete) and context menus, `.searchable` as in `BooksView` and `NotesView`, a Tag filter, an Add button opening the Save sheet, and Bookmark Details as a sheet on iPhone. `AppLinks` opens Bookmark Details for `penta://bookmarks/<id>`.
- **Web**: a Bookmarks view in the shell with the same list, Save dialog, Bookmark Details, Reader and search field; the `/bookmarks/<id>` route opens Bookmark Details; the bookmarklet's Save route opens the Save dialog with the handed HTML.

## Testing Decisions

- **Test external behaviour through the module interfaces only**: give HTML, an Address, a store or two Device folders, then check what the interface returns and which files exist. Never check internals.
- **Extraction** (`penta-bookmarks`, tests in the source file), with small HTML fixtures modelled on real pages: an article on a blog, a news page with ads and a comment section, a docs page, a home page that isn't an article, broken markup, metadata from Open Graph, `<meta>` and JSON-LD, missing metadata falling back, headings below `###`, tables, code blocks, nested lists, relative and `srcset` image addresses, videos and iframes. Expect the Markdown, the details and the article decision. Prior art: the EPUB parsing and Book Text tests in `penta-books`, and the Markdown module tests in `penta-base`.
- **Address normalisation**: tracking parameters, `#` parts, case of scheme and host, parameters that must be kept.
- **Bookmarks store** (on a temporary folder): Save with and without an Article, with images missing; Saving a duplicate Address; listing order and Tag narrowing; renaming and Tagging; Add Article and Drop Article; Delete taking images and state; Search and Article Search with case and accent folding, ordering and snippet ranges with emoji; Markup and Reading Progress round-trips. Prior art: the Notes store tests and the Books Markup and progress tests.
- **Shared Markup**: the Books Markup and Preferences tests move with the code and keep passing; the palette migration has a test with an old Books palette.
- **Sync, end to end** (`penta-cloud`): two Device folders against one directory storage with `sync_folders`, covering a Bookmark with images reaching the other Device, a Title rename against a Tag change, Highlights on both sides, Drop Article against new Markup, Delete against an edit, the same Address Saved on both Devices, the palette shared between Books and Bookmarks, and the other Contexts Syncing unchanged. Prior art: the Notes and Books merge hook tests and the multi-Device Sync tests.
- **CGI script**: a test that runs the script against a local HTTP server and checks the refusals (schemes, private addresses, a redirect to one, size, time, content types) and a successful download. Run it in CI where the image is built.
- **Clients**: thin model tests only (`BookmarksModelTests`, a web `BookmarksModel.test.ts`, `CloudBackingBookmarks.test.ts` like `CloudBackingNotes.test.ts`), plus a web test that the Save route accepts the bookmarklet's message and nothing else. Check the layout by eye: add `SCREEN=bookmarks` and `SCREEN=article` to `make screenshot` for mac, ipad, iphone and web, in light and Dark mode.

## Out of Scope

- Links from Notes or other Items to Bookmarks, and Links to a single Highlight
- A Table of Contents in the Reader
- Unread / Read states or a reading queue
- Refreshing an Article when the page changes; keeping several versions
- Full-page or pixel-exact copies of a page, PDFs of a page
- Editing an Article; text on a Bookmark without an Article
- Folders or Collections for Bookmarks
- Browser extensions for Chrome or Firefox, and the Web Share Target API
- Importing from raindrop.io, Pocket or browser bookmarks; exporting Highlights
- Page Style for Articles
- Sort orders other than newest Saved
- Automatic Saving of the Article later for Bookmarks Saved offline

## Further Notes

- Glossary terms: **Bookmark**, **Article**, **Save**, **Address**, **Add Article**, **Drop Article**, **Open Page**, **Bookmark Details**, **Title**, **Site**, **Cover**, **Excerpt**, **Author**, **Published**, **Saved**, **Reader**, **Last Read**, **Immersive Mode**, **Search** and **Article Search** (Bookmarks glossary). **Reading Progress** and **Markup** with its **Highlights**, **Comments** and **Highlight Colors** are the App glossary's, shared with Books; **Tags** are the App glossary's.
- Moving the palette out of the Books folder is hard to reverse and changes Books' Sync. Record it in an ADR when it is done.
- Logged-out downloads through the CGI script give no Article for login-only pages; the bookmarklet and the Share sheet are the way to Save those.
