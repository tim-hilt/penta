# Fix the cq hotspots: one change, one place

Status: ready-for-agent
**ADRs:** ADR-0001, ADR-0014, ADR-0016, ADR-0017, ADR-0020; Drawings ADR-0007, ADR-0008, ADR-0010

## Problem Statement

`cq` (hotspots, coupling, functions) shows one dominant cost: a small change has to be made in many files, in several languages.

1. **Sync folders are listed by hand in six places.** Adding a Context to Cloud Backing touches the cloud crate, both bindings, the web Core interface and both runners. The copies have already drifted (see `sync-folder-list`).
2. **Rules for editing Tasks, Notes and Bookmarks live in the client models.** Comparing Tags and Blockers, trimming, and "an empty Title keeps the saved one" each exist twice, in Swift and TS. The two copies already differ (see `exact-item-edits`).
3. **The bindings' root modules mix everything.** The native and wasm root modules (about 1,700 and 1,500 lines of code) mix cloud sign-in, Sync, the Drawing Editor and its value types. A change to one of them means reading through all the others. Coupling between the core and each binding is 0.9 or higher.
4. **Some views and setup functions are too large to change safely.**
   - The Tasks view file holds 26 types and is the most-changed file in the repo.
   - The Save Bookmark sheet keeps one hidden state machine in six separate state flags (nesting 7, cognitive 50).
   - The web app's Canvas and app setup each sit in one function of about 250 lines.
5. **Some functions are complex for reasons other than their domain.** Resizing one Element and resizing many each work out the new box size their own way. The Tasks launch fixture is a chain of launch-argument checks.
6. **The image placeholder is ported twice.** The SVG path parser and placeholder fills exist in Swift and in TS. The TS parser is the most complex function in the repo (cognitive 62), and it only exists to draw two fixed icons.

For the developer, every one of these turns a small feature into a cross-language edit with room to drift. For the user, the drift has already shown up as bugs: stale Highlight Colors in the web Article reader, and Task Titles trimmed on the web but not on Apple devices.

## Solution

Each rule gets exactly one owner, at the lowest layer that can own it.

- **Points 1 and 2 are already specified** in `.scratch/sync-folder-list/spec.md` and `.scratch/exact-item-edits/spec.md`. Those specs are authoritative. This spec only orders them with the rest.
- **Point 3:** both binding crates get one module per concern, with the same module names on both sides. Each root module keeps only shared plumbing.
- **Point 4:** the large views and setup functions split along the seams they already have, and the Save Bookmark sheet's state becomes one explicit stage.
- **Point 5:** resizing works out "the new box" once, and the launch fixture becomes a table.
- **Point 6:** the core describes the image placeholder as geometry, like everything else it draws. Both clients' SVG parsers and placeholder ports go away.

The user sees no change, except that the drift bugs listed above are fixed by points 1 and 2.

## User Stories

### Sync folders (point 1; details in `sync-folder-list`)

1. As a developer, I want to add a Sync folder by adding one entry to one list in the cloud crate, so that a new Context can't be half-wired.
2. As a developer, I want both runners to loop over the folders the core hands them, so that `runStep` and `start_contexts` stop growing with every Context.
3. As a user of the web app, I want my Bookmarks' Highlight Colors to update when they change on another Device, so that every Device shows the same colours.

### Editing items (point 2; details in `exact-item-edits`)

4. As a user, I want saving a Task's sheet to write its file once, so that Sync uploads one change.
5. As a user, I want the same Task edit to save the same Title on every Device.
6. As a developer, I want the stores to offer "set exactly" for Tags and Blocked by, so that client models stop comparing saved and wanted values.

### Bindings (point 3)

7. As a developer, I want the native and wasm bindings split into the same modules (one per Context, plus Drawing and cloud), so that a change to one Context touches one module per binding.
8. As a developer, I want a binding module's name to tell me which core crate it wraps, so that I find the mirror of a change in the other binding without searching.
9. As a developer, I want each root module to hold only what every module shares (errors, Item ids, the text measurer port), so that reading it takes minutes, not an hour.
10. As a developer, I want cloud sign-in (WebDAV, iCloud Drive, Google Drive, OneDrive) in a module of its own, so that a provider change can't break the Drawing Editor's bindings by accident.
11. As a developer, I want the Drawing Editor and its value types (pointer events, Tools, Properties, Commands) in a module of its own, so that Canvas work and Sync work don't conflict in one file.
12. As a developer, I want the public names the clients see to stay exactly the same, so that no Swift or TS caller changes.

### Views and setup (point 4)

13. As a developer, I want the Tasks view file split into the list (rows, groups, drop handling), the sheets (new and edit Task, Blocked by) and quick actions, so that an edit-sheet change doesn't touch the file the list lives in.
14. As a developer, I want the Save Bookmark sheet's stage to be one value (entering an address, working, draft, already saved), so that impossible combinations, like a draft and a saved Bookmark at once, can't be represented.
15. As a user, I want the Save Bookmark sheet to behave exactly as today: invalid address, progress, Keep Article, Add Article, and Save, Done or Next. That way nothing I rely on changes.
16. As a developer, I want each Save Bookmark stage's sections in their own small view, so that the sheet's body reads as "which stage shows what".
17. As a developer, I want the web app's Canvas setup split into named steps (renderer, input, toolbars, Sync of the open Drawing), so that I can change one without reading 300 lines.
18. As a developer, I want the web app's start split the same way (routing, Contexts, Cloud Backing), so that adding a Context to the web app touches one step.
19. As a developer, I want the Tag Picker and the share extension's Tags field broken into smaller subviews where nesting reaches 6, so that each level can be read alone.

### Complex functions (point 5)

20. As a developer, I want resizing one Element and resizing many to share one "new box from handle, pointer, from-centre and keep-ratio" rule, so that a fix to how a handle drags lands in both.
21. As a user, I want resizing to behave exactly as today, including flipping past the opposite edge and keeping the ratio of turned Elements, texts and groups.
22. As a developer, I want the Tasks launch fixture driven by a table from launch argument to sample setup, so that adding a UI-test scenario is one row.
23. As a developer, I want functions whose complexity is the domain's (protocol dispatchers, the WebDAV listing parser, the ZIP reader, fractional index keys, the Command title table) left alone, so that refactoring effort goes where it lowers complexity.

### Image placeholder (point 6)

24. As a user, I want an image without pixels to show Excalidraw's grey box with a picture icon, or the crossed-out icon if loading failed, exactly as today on every client.
25. As a user in dark mode, I want the placeholder in Excalidraw's dark colours, as today.
26. As a developer, I want the placeholder's paths and colours to come from the core with the rest of the image's geometry, so that no client parses SVG.
27. As a developer, I want the placeholder to need no new binding calls, so that point 3's surface doesn't grow.
28. As a user, I want the placeholder to stay sharp at any zoom, so that it looks like every other Element.
29. As a developer, I want the app and the wasm to get no bigger from this, beyond two fixed paths, so that the size budget holds.

## Implementation Decisions

**Order:** first point 1, then 2, then 3. Point 3 is much smaller once 1 and 2 have removed about 20 binding methods. Points 4, 5 and 6 don't depend on anything and can run in parallel. Each point is one or more issues of its own.

**Points 1 and 2:** as decided in their specs. Nothing here overrides them.

**Point 3: binding modules.**
- Both binding crates get the same modules:
  - one per Context crate they wrap (Tasks, Notes, Bookmarks, Books, command menu, Markdown; most already exist)
  - a Drawing module (Editor, Geometry, value types and enums, the Drawing helpers: same Drawing, Item ids, dark-mode colour)
  - a cloud module (connection, sign-in, the Sync observer and status, the Sync runner or step types)
- Each root module keeps only module declarations and what more than one module uses. Natively that's the errors and the text measurer port. In the wasm crate it's also the enum-mirroring macro and the start hook.
- Names and shapes visible to Swift and TS stay byte-for-byte the same (ADR-0014). Generated Swift and the wasm TS typings must not change except for ordering.
- Rejected: generating both bindings from one source (a shared macro or a generator). UniFFI and wasm-bindgen attributes don't combine cleanly, and a generator is a dependency (ADR-0014's considered options still hold). We accept the "made twice" cost. This change only makes each half easy to find.

**Point 4: views and setup.**
- The Tasks view splits into files by concern: list (list view, rows, group headings, drop handling, sort menu, closed toast), sheets (new Task, edit Task, edit form, Blocked by) and quick actions. Types stay private to their file where they can. This is a pure move.
- Save Bookmark sheet: one stage value replaces the separate draft, saved, invalid, working, progress and adding-failed state.
  ```
  enum Stage { address(invalid: Bool), working(progress: Double?), draft(SaveDraft), saved(Bookmark, addingFailed: Bool) }
  ```
  The toolbar's confirm button and the sections switch on it. Moving from one stage to the next, given what `prepare` or Add Article returned, is a pure function beside the stage, so it can be unit-tested without UI. The text fields' own state (address, title, tags, keep article) stays separate, because the user edits it.
- The web Canvas and app setup functions become a short top-level function that calls one named function per step. State shared between steps goes into one context object, not long parameter lists.
- The Properties panel stays as it is. Its cognitive score comes from a flat list of `if section { group }`, which reads fine; `cq` overrates it.

**Point 5: complex functions.**
- The transform module gets one pure rule: given a box, a handle, the pointer, from-centre and keep-ratio, return the new width, height, anchor and flips, or nothing if the box would collapse. Resizing one Element and resizing many both use it. Each keeps its own rules about what to do with the Elements (text font size, turned Elements, groups).
- If tests show that one and many differ on purpose, the way Excalidraw's two functions do, share only the part that is identical and comment where they differ and why.
- The Tasks launch fixture becomes a table from launch argument to sample setup (Filters, sample Tasks, which screen to open).
- Explicitly left alone: the Sync runners' `answer` dispatch, the WebDAV listing parser, the ZIP and EPUB package readers, fractional index keys, the Command title table, the Editor's command dispatch, line-break rules, and test fakes.

**Point 6: placeholder in the core.**
- The Drawing crate's image geometry gets the placeholder fills of each image: a box path, then the icon paths. They are given in the image's own frame (origin top-left, unturned, unmirrored) as verbs and coords in the existing Geometry buffers, each with its colour. An image record points at its placeholder parts, which aren't drawn in z-order like normal parts.
- Clients draw those fills, transformed like the image, while they have no pixels for its file, and draw the pixels otherwise. Whether pixels exist stays the client's knowledge.
- Colours are display colours (Drawings ADR-0010). Light and dark use Excalidraw's own placeholder greys, not the dark-mode transform, as today. The geometry is already regenerated when dark mode is switched.
- The icon artwork (Excalidraw's two Font Awesome paths with their transforms) is turned into verbs and coords once, by the core, from fixed data. The core may parse those two path strings at build or first use, or keep them pre-converted. Either way, no SVG parser ships in a client.
- This stays within Drawings ADR-0008: the core describes *what* to draw as resolution-independent paths and doesn't tessellate. The image module's comment that the placeholder is the client's job is updated.
- Removed: the Swift and TS SVG path parsers, both placeholder ports, and their tests. The placeholder tests move into the Drawing crate.
- Rejected: a new binding call for the placeholder. It would add a method to both bindings (against point 3) and a copy per frame, where the Geometry path is zero-copy (Drawings ADR-0007).

## Testing Decisions

- **Good tests check external behaviour at the highest seam:**
  - what the store wrote
  - what the geometry describes
  - what the user sees in a UI or reference test

  They never check how a module is split. Pure moves (points 3 and 4, apart from the Save Bookmark stage) add no tests. The guard is the existing suites passing unchanged, plus `make check`.
- **Points 1 and 2:** as in their specs.
- **Point 3:**
  - Existing tests: `CoreBindingsTests` and every Swift and TS model test.
  - Also check that the generated Swift bindings and the wasm `.d.ts` hold the same public names before and after the change.
- **Point 4:**
  - Save Bookmark: the sheet has no UI tests today, and `BookmarksModelTests` only cover `prepare`. Write the stage-transition tests first (red, green):
    - invalid address
    - draft, with Keep Article preset from the Article
    - existing Bookmark, both with and without a `found` handler
    - Add Article succeeding and failing

    Then check the sheet by eye in the simulator.
  - Tasks view: `TasksUITests`.
  - Web setup: the existing browser and model tests.
  - Check the layout by eye with `make screenshot SCREEN=tasks` and `SCREEN=task`.
- **Point 5:**
  - The transform module's inline resize tests are the guard.
  - Write tests for the shared "new box" rule first (red, green). Cover each handle, from-centre, keep-ratio, flipping past the anchor, and a collapsing box.
  - Launch fixture: `TasksUITests` keep passing.
- **Point 6:**
  - Write Drawing crate tests first: an image's placeholder fills for a box, the icon size capped at 100 Scene units and 40% of the shorter side, no icon for an empty box, the failed icon on error, dark colours in dark mode.
  - Port the expected values from `ImagePlaceholder.test.ts` and `SvgPathData.test.ts` (and the placeholder cases in `ImageRenderingTests`) before deleting them.
  - The reference image tests (`ImageRenderingTests`, `ImageRendering.browser.test.ts`, `CanvasReferenceTests`, `CanvasReference.browser.test.ts`) must pass without re-recording. If any reference changes, that's a finding.
- Run the full `make test-ui` once at the end of each point. Run the rclone Sync tests once at the end of point 1.

## Out of Scope

- Anything listed as out of scope in `sync-folder-list` or `exact-item-edits`.
- Generating the bindings from one source.
- Porting the Sync runner's `answer` out of TS. ADR-0016 keeps an I/O runner per platform.
- Refactoring the functions listed as "left alone" in point 5.
- Any UI or behaviour change, beyond the drift fixes in points 1 and 2.
- Raster image decoding and caching, which stay with the clients (Drawings ADR-0008).

## Further Notes

- Source: `cq hotspots`, `cq coupling` and `cq functions` (by cyclomatic, cognitive, nesting and lines of code), run on `bf7c5e5`.
- `cq` caveats, for whoever re-runs it:
  - The Tasks store's score is inflated by its inline tests (about 1,560 of 2,723 lines).
  - The coupling report still lists deleted paths (`ExcalidrawNative`, `WorkingTitle`, `crates/core`).
  - `ReaderContent.swift` reports parse errors on a nested `#if`, so its numbers can't be trusted.
  - The knowledge report is meaningless with one author.
- Success check: after all six points, `crates/web` ↔ `Core.ts` and the client Tasks models ↔ the Tasks bindings should drop well below today's coupling of about 0.7. `parseSvgPath` and `SVGPathData` should be gone from `cq functions`.

### Re-measure (issue 17)

`cq` at `bf7c5e5` (before) vs `66eef8b` (after). Coupling is over all history (`--since 2000-01-01`); it only counts shared commits, so it barely moves until new commits dilute the old ones. `--since` after the baseline lists nothing yet.

| Metric | Before | After |
|---|---|---|
| `crates/bindings/src/lib.rs` sloc / cyclomatic | 1730 / 228 | 55 / 5 |
| `crates/web/src/lib.rs` sloc / cyclomatic | 1477 / 241 | 62 / 4 |
| `TasksView.swift` sloc | 819 | 378 |
| `Core.ts` cyclomatic | 125 | 106 |
| `parseSvgPath`, `SVGPathData` (cognitive 62, 48) | present | gone |
| `SaveSheet.body` cognitive / cyclomatic | 50 / 16 | 18 / 12 |
| `resize_many` cognitive | 49 | 37 |
| `CloudBacking.runStep` cognitive | 30 | 36 |
| `web/src/lib.rs` ↔ `Core.ts` coupling | 0.74 | 0.72 |
| `TasksModel.swift` ↔ `bindings/tasks.rs` | 0.72 | 0.72 |
| `web/src/tasks.rs` ↔ `web TasksModel.ts` | 0.63 | 0.64 |

Missed: the three coupling targets (history-based; see `.scratch/cq-hotspots/issues/18-recheck-coupling.md`) and `runStep` (see `19-run-step-cognitive.md`). `resize_many` improved but is still in the top 5 by cognitive.
