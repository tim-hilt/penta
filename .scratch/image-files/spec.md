# Image Files: a PNG that is also the Drawing

Status: ready-for-agent
**ADRs:** ADR-0041, ADR-0040, ADR-0003, ADR-0010, ADR-0011, ADR-0009, ADR-0007, ADR-0014

## Problem Statement

A Drawing that leaves the app is either a `.excalidraw` file, which nothing but an Excalidraw editor can show, or an exported PNG, which can't be edited again. In a project's repository, the `.excalidraw` Disk File shows up as JSON on a git host and in a README, and a PNG made alongside it falls out of date with the first edit. An exported PNG that is handed on, or copied into a chat, is a dead end: to change it, the user needs the Drawing it came from.

## Solution

Every file that leaves the app is an **Image File**: a PNG of the Drawing (or of the Selection) with its Elements embedded, named `.excalidraw.png`, the way draw.io writes `.drawio.png`. Any image viewer, git host or README shows it as a picture. The app, excalidraw.com and the VS Code Excalidraw extension open it as a Drawing. **Export**, **Save As…**, **Save a Copy…** and the Gallery card's share all produce Image Files. **Open…** and **Import…** accept Image Files, plain `.excalidraw` files, and any PNG with a Drawing embedded. A Disk File that is an Image File gets a new picture whenever its Scene changes. Drawings inside the app and in Cloud Backing stay plain `.excalidraw`.

## User Stories

### Export

1. As a user, I want Export to make an Image File, so that the picture I hand on can be edited again.
2. As a user, I want Export of a Selection to embed only the selected Elements (and their images), so that the file opens as exactly what the picture shows.
3. As a user, I want Export of an unselected Drawing to embed the whole Scene, so that the file is the whole Drawing.
4. As a user, I want Export to offer the name `<Drawing>.excalidraw.png`, so that the file says what it is.
5. As a user, I want no "embed the Drawing" switch, so that Export stays one choice and every exported file can be edited again.
6. As a user, I want Copy to Clipboard to copy the same Image File, so that pasting it into this app or excalidraw.com brings the Elements back.
7. As a user, I want Copy to Clipboard to still paste as a picture in apps that know nothing of Drawings, so that a chat or a document shows the picture.
8. As a user, I want the picture in light mode at 2x on white paper, whatever my Appearance or the Drawing's background colour, so that exports look the same everywhere (ADR-0010).

### Save As and Save a Copy

9. As a user, I want Save As… to write an Image File and tie it as the Drawing's Disk File, so that my project gets a picture that is also the Drawing.
10. As a user, I want Save a Copy… to write an Image File, so that the copy I hand on shows as a picture and opens as the Drawing.
11. As a user, I want the save panel to suggest `<Drawing>.excalidraw.png`, so that I don't have to type the suffix.
12. As a Chromium user, I want the save picker to suggest `<Drawing>.excalidraw.png` and not grey out existing `.excalidraw.png` files, so that I can replace one.
13. As a Safari or Firefox user, I want Save a Copy… to download `<Drawing>.excalidraw.png`, so that I get the same file as everyone else.
14. As a user, I want Save As… and Save a Copy… to always write the whole Drawing, Selection or not, so that they never lose Elements.

### Gallery

15. As a user, I want a Gallery card's share to share an Image File, so that it previews as a picture in the share sheet and in the receiving app.
16. As a user, I want sharing a Drawing that isn't open to work without opening it, so that I can share straight from the Gallery.

### Open and Import

17. As a user, I want Open… to accept an Image File and keep it in step as the Drawing's Disk File, so that a project's `.excalidraw.png` becomes a Drawing in the app.
18. As a user, I want Open… and Import… to still accept `.excalidraw` files, so that existing projects keep working.
19. As a user, I want Open… and Import… to accept a PNG that excalidraw.com exported with "Embed scene" (named plain `.png`), so that those files come in as Drawings too.
20. As a user, I want Open… or Import… of a PNG with no Drawing in it refused with "*photo.png* has no Drawing in it", so that I know why nothing opened.
21. As a user, I want a Drawing Opened from `arch.excalidraw.png` named "arch", so that the suffix doesn't end up in the Gallery.
22. As a Mac user, I want "Open With → penta" on an `.excalidraw.png` in Finder to Open it, without penta becoming the default for PNGs, so that Preview stays my image viewer.
23. As an iPhone or iPad user, I want "Open in penta" or a share from Files on an `.excalidraw.png` to Open it in place, so that a project's Image File is kept in step.
24. As a user, I want opening an Image File that is already a Drawing's Disk File to open that Drawing, so that I never get two Drawings for one file.

### Keeping a Disk File in step

25. As a developer, I want a Disk File that is an Image File to get a new picture whenever its Scene changes, so that the picture in my repository is never out of date.
26. As a developer, I want a Disk File that is an Image File rewritten only when its Scene changed, never just because the picture would come out a little different (another Device, another renderer), so that `git status` shows a change only when there is one.
27. As a developer, I want an edit made to the Image File elsewhere (a `git pull`, VS Code) merged into the Drawing per Element, as with `.excalidraw` Disk Files, so that neither side's edits are lost.
28. As a developer, I want the merged result written back with a new picture, so that the file's picture matches its Drawing.
29. As a developer, I want a `.excalidraw` Disk File to stay `.excalidraw`, never renamed or converted, so that the app never changes my project's file names.
30. As a developer, I want an Image File emptied of all Elements to still be a valid PNG (a small blank white picture), so that the file never breaks a README.
31. As a user, I want the Image File's Drawing written the way excalidraw.com writes it, so that excalidraw.com and VS Code open what the app wrote, and the app opens what they wrote.

### Paste and drop

32. As a user, I want pasting an Image File onto the Canvas to add its Elements where I paste, so that a copied export comes back as Elements.
33. As a user, I want dropping an Image File onto the Canvas to add its Elements where I drop, so that dragging one in from Finder or Files works like pasting.
34. As a user, I want a PNG with no Drawing in it still pasted and dropped as a picture, as today, so that nothing changes for ordinary images.
35. As a user, I want an Image File pasted or dropped as one undo step, with its Elements selected, so that I can move them or undo it at once.
36. As a user, I want the pasted Elements to get new ids when the Drawing already has those ids, as with pasting copied Elements, so that pasting the same export twice gives two copies.

### Across Devices

37. As a user, I want my other Devices to get the Drawing through Cloud Backing as a plain `.excalidraw` Drawing, so that Sync stays small and fast (ADR-0011).

## Implementation Decisions

- **The file format.** The format excalidraw.com writes (`data/image.ts`, `data/encode.ts`): a `tEXt` chunk named `application/vnd.excalidraw+json`, placed before `IEND`, whose Latin-1 text is the JSON `{"version":"1","encoding":"bstring","compressed":true,"encoded":"<zlib bytes as a byte string>"}`. Inside is the `.excalidraw` document the app writes anyway. excalidraw.com reads the *first* `tEXt` chunk, so the app writes it as the only one. For reading, the app also accepts `compressed:false` and the older form where the chunk holds the document unencoded.
- **The core owns the container; clients compress.** A new Image File module in the Drawings crate is pure and has no zlib: it puts already-deflated Drawing bytes into a PNG (replacing an embedded Drawing that is already there) and gets the embedded Drawing out of a PNG, reporting it as compressed bytes or as a plain document, or reporting that there is none. Clients deflate and inflate with the platform's zlib: the Compression framework on Apple, `CompressionStream`/`DecompressionStream("deflate")` in the browser. This keeps zero dependencies (ADR-0041). Bound through UniFFI and the hand-written wasm bindings. Plain JSON as in ADR-0009.
- **The Drawing of a scope.** The editor gets a call that returns the `.excalidraw` document of an `ExportScope`: for the Selection, the selected Elements with what export draws with them (Labels, containers, groups) and the files they use; for the Scene, the whole Drawing. Export uses it, so that the embedded Drawing matches the picture.
- **One Image File module per client, the seam everything else uses.** It does two things: it turns a Drawing's bytes (and a scope) into Image File bytes (draws the picture, deflates, embeds), and it reads a file's bytes into a Drawing's bytes, accepting `.excalidraw` JSON, an Image File, or any PNG with a Drawing, and otherwise reporting that the file is not a Drawing. Disk Files, Open/Import, Save As/Save a Copy, Export, Copy to Clipboard, the Gallery share and paste/drop all go through it. Drawing the picture goes through a port so tests can fake it: the existing offscreen export renderer for an open Editor, and the thumbnail path (Drawing bytes → offscreen picture) for a Drawing that isn't open.
- **The picture.** Light mode, 2x, on white paper, exactly as Export draws today, for Export and Disk Files alike. An empty Drawing gets a small blank white picture.
- **Disk File exchange.** The core exchange stays as it is: it compares and merges Drawing bytes. The client reads the Disk File through the Image File module before the exchange. When the exchange asks for a Disk File write, the client writes an Image File, or `.excalidraw` JSON if the Disk File is `.excalidraw`. That is decided by the file's name: a name ending in `.png` is an Image File. The last-exchanged bytes stay Drawing bytes, so pixels never take part in comparing.
- **Names.** A Drawing made from a file drops `.excalidraw.png`, `.png` or `.excalidraw` from its name. Suggested file names are `<Drawing>.excalidraw.png`.
- **Paste and drop.** Image bytes that are pasted or dropped are first read through the Image File module. If they hold a Drawing, its Elements are added at the point through the core's paste, which learns to take a `.excalidraw` document besides `excalidraw/clipboard` JSON (same id renaming, one undo step, pasted Elements selected). Otherwise they go to today's image insertion.
- **Apple.** Export, Save As…, Save a Copy… and the Gallery share use the PNG type and a suggested `.excalidraw.png` name. The apps add a document type for `public.png` with the Editor role and Alternate rank, beside the existing `.excalidraw` type, and Open/Import pickers allow both. The pasteboard gets the Image File's bytes as PNG.
- **Web.** File pickers filter on `image/png` with `.png` and on the existing `.excalidraw` type, never on the two-part extension, which macOS pickers grey out. `suggestedName` is `<Drawing>.excalidraw.png`. The clipboard gets the Image File as `image/png`.

## Testing Decisions

- Test behaviour through the highest seam, never internals: which bytes end up in a file, on the clipboard or in the Scene for given inputs.
- **Core (Rust, in the source files).**
  - Image File module: a Drawing put in and got out again is the same; a PNG the app made plus its Drawing is still a valid PNG (CRCs, `IEND` last, the picture's chunks unchanged); putting a Drawing into an Image File replaces the old one, leaving one `tEXt` chunk; a committed fixture Image File exported by excalidraw.com with "Embed scene" is read; an uncompressed and a legacy unencoded chunk are read; non-PNG bytes, or a PNG without the chunk, report no Drawing.
  - The editor's Drawing of a scope: the Selection's Elements with their Labels and files; the Scene in full.
  - Paste of a `.excalidraw` document: Elements added at the point, ids renamed on collision, one undo step.
  - Prior art: the tests in `disk_file.rs`, `clipboard.rs` (with its excalidraw.com fixture) and `merge.rs`.
- **Web (vitest).** The Image File module with a fake painter and the real `CompressionStream`: round trip; `.excalidraw` JSON, plain PNG and Image File inputs. `DiskFiles`, `DrawingExport` and `Gallery` tests extended through their existing fakes: Save As writes an Image File; a scene change writes a new one and no change writes nothing; an outside edit in an Image File is merged; a `.excalidraw` Disk File stays JSON; Open of a PNG without a Drawing is refused; names. Prior art: `DiskFiles.test.ts`, `DrawingExport.test.ts`, `Gallery.test.ts`, `PngEncoder.test.ts`. One browser test checks that the real export renderer and embedding produce a decodable PNG (prior art: `PngExport.browser.test.ts`).
- **Apple (Swift Testing).** The same cases over temporary folders as Disk Files, plus `ExportedImage` producing an Image File named `.excalidraw.png`, and pasting or dropping an Image File adding Elements. Prior art: `DrawingStoreTests`, `PNGExportTests`, `DroppedFilesTests`.
- **Interop by hand, once:** an Image File from the app opens on excalidraw.com and in VS Code, and one from excalidraw.com opens in the app. The fixture test covers the second case from then on.

## Out of Scope

- Image Files inside the app's storage or in Cloud Backing (ADR-0041).
- Converting or renaming existing `.excalidraw` Disk Files.
- SVG with an embedded Drawing (excalidraw.com's `.excalidraw.svg`).
- An "embed the Drawing" switch, scale, dark mode or background options in Export.
- A suffix of our own instead of `.excalidraw.png`.
- Image Files for other Contexts.
- Recovering the Drawing from an Image File whose `tEXt` chunk a platform removed (Photos, some clipboards): only the picture is left.

## Further Notes

- Glossary: **Image File**, **Export**, **Disk File**, **Open**/**Save As**, **Import**/**Save a Copy** in the Drawings glossary.
- An Image File in git is binary. A diff shows only that it changed, so the guarantee in story 26 (no write without a Scene change) matters more than for JSON.
- The domain term is ours (Image File) and the suffix is Excalidraw's. Moving away from the Excalidraw name later means changing the suffix, not the language.
