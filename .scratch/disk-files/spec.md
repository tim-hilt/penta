# Disk Files: Drawings kept in step with a file outside the app

Status: ready-for-agent
**ADRs:** ADR-0040, ADR-0011, ADR-0019, ADR-0020, ADR-0003, ADR-0009, ADR-0016

## Problem Statement

A `.excalidraw` file often belongs to a project: it sits in a repository beside the code it explains. Today the app can only take such a file in as a copy and hand one back as a download (web) or an export (Apple). The project's file and the Drawing drift apart at once; every edit has to be carried back by hand, and an edit made in the project (a `git pull`, the VS Code Excalidraw extension) never reaches the Drawing. The web app's Save As isn't even a Save As: it downloads with a fixed name, without asking where or under which name.

## Solution

A Drawing can have a **Disk File**: a `.excalidraw` file outside the app that it is kept in step with, on one Device only. **Open…** makes a file a Drawing tied to it; **Save As…** writes a Drawing to a new file and ties it. **Import…** and **Save a Copy…** do the same as one-off copies. The Drawing stays an ordinary Drawing in the Gallery and in Cloud Backing; every autosave also writes the Disk File, and edits made to the Disk File elsewhere are merged in per Element when the Drawing is opened or the app comes to the front. Other Devices see a plain Drawing. Available on Mac, iPad, iPhone and in Chromium browsers; Safari and Firefox get Import… and Save a Copy… only.

## User Stories

### Opening and importing

1. As a developer, I want to Open… a `.excalidraw` file from my project folder, so that I can edit it in the app and have my edits land in the project.
2. As a user, I want Open… and Import… in a menu behind a folder button next to New Drawing in the Gallery, so that I find them where Drawings are made.
3. As a Mac user, I want Open… and Import… in the File menu, Open… on ⌘O, so that they are where every Mac app has them.
4. As a user, I want Open…, Import…, Save As… and Save a Copy… as Commands in the Command Menu, so that I can reach them by typing.
5. As a user, I want Import… to make a Drawing that is a copy, not tied to the file, so that I can take a file in without changing it later.
6. As a user, I want a Drawing I Open… to take the file's name, or the next free one ("arch 2") if the Gallery has that name, so that I recognise it.
7. As a Mac user, I want "Open With → penta" on a `.excalidraw` file in Finder to Open it, without penta becoming the default app, so that I start from my project folder.
8. As an iPhone or iPad user, I want "Open in penta" or a share from Files to Open a `.excalidraw` file in place, so that a file in another app's folder (e.g. a git client's) is kept in step.
9. As a user, I want opening a file that is already some Drawing's Disk File to open that Drawing, so that I never get two Drawings for one file.
10. As an Apple user, I want opening a file from the app's own `Drawings` folder to just open that Drawing, so that nothing is duplicated.
11. As an iCloud Drive user, I want opening a file from the Cloud Provider's `penta/Drawings` folder to Import it, with a short notice why, so that it never races Cloud Backing.

### Saving

12. As a user, I want Save As… to ask for a folder and a name, starting in Downloads (where the platform lets it) with the Drawing's name filled in, so that I can put the Drawing into a project.
13. As a user, I want the Drawing to keep saving to the file chosen in Save As…, and to take its name (the next free one if taken), as in any desktop app, so that the project's file stays current.
14. As a user, I want Save a Copy… to ask for a folder and a name the same way, and write a one-off copy, so that I can hand a Drawing on without tying it.
15. As a Safari or Firefox user, I want Save a Copy… to download the Drawing under its name, and Open…/Save As… not to be offered, so that I see only what my browser can do.
16. As a Mac user, I want Save a Copy… on ⌘S and Save As… on ⇧⌘S, so that the keys I reach for do something useful in an autosaving app.
17. As a web user, I want ⌘S/Ctrl+S, ⇧⌘S and ⌘O to do the app's commands while a Drawing is open, instead of the browser saving or opening a page, so that the shortcuts match the Mac.
18. As a user, I want Save As… onto another Drawing's Disk File (after the picker asked to replace it) to replace the file and end the other Drawing's tie, so that a file has one Drawing.

### Keeping in step

19. As a user, I want every autosave of a Drawing with a Disk File to write the Disk File too, so that my editor and `git status` see my changes as I draw.
20. As a developer, I want the Disk File written in the app's usual file format (excalidraw.com's layout) and only when the Scene has changed, so that opening or viewing a Drawing never makes a diff.
21. As a developer, I want the Drawing's Item ID written into the Disk File once, so that the file finds its Drawing again on another Device or after site data is cleared.
22. As a developer, I want edits made to the Disk File outside the app (a `git pull`, another editor) merged into the Drawing per Element when I open it or come back to the app, so that neither side's edits are lost.
23. As a user with a Drawing open, I want such outside edits to appear on the Canvas without an undo step and without disturbing what I'm dragging or typing, as Cloud Backing's changes do, so that it feels like any remote change.
24. As a user, I want the merged result written back to the Disk File only if it differs from it, so that the project sees a change only when there is one.

### Permission and failures

25. As a web user whose browser asks again for permission after a reload, I want the Drawing to open and save in the app as usual, with "Allow saving to arch.excalidraw" offered, so that I'm never blocked.
26. As a web user, I want changes made while permission was missing written to the Disk File once I allow it again, so that nothing is left behind.
27. As a user whose Disk File was deleted or moved on disk, I want the Drawing kept in the Gallery, no longer tied, with a short notice, so that I know why the project no longer updates.
28. As a user, I want deleting a Drawing, here or through Cloud Backing, to leave its Disk File untouched, so that the app never deletes a file in my project.

### Seeing and ending it

29. As a user, I want a small badge on a Gallery card whose Drawing has a Disk File on this Device, so that I see which Drawings belong to a project.
30. As a user, I want the open Drawing's main menu to show "Saved to arch.excalidraw", so that I know where it goes.
31. As a Mac user, I want the window's subtitle to show the Disk File's name, so that I see it at a glance.
32. As a user, I want Stop Saving to File in the main menu, ending the tie and keeping both the Drawing and the file, so that I can detach a Drawing from a project.
33. As a user, I want renaming a Drawing in the app to leave its Disk File's name alone, so that my project's file names stay mine.

### Across Devices

34. As a user with several Devices, I want the tie to stay on the Device that made it, so that my iPad doesn't try to reach a file on my Mac.
35. As a user, I want my other Devices to get the Drawing through Cloud Backing as a plain Drawing, so that I can keep working on it anywhere.
36. As a user, I want a Drawing changed on another Device to reach its Disk File after Sync brings it in, at the next autosave, open or return to the app, so that the project gets those changes too.
37. As a web user, I want clearing the site's data to drop the ties but not the Drawings on other Devices or the Disk Files, so that nothing on disk is lost.

## Implementation Decisions

- **One pure seam in the core.** A new Disk File module in the Drawings crate decides an exchange without I/O: given the app copy's bytes, the Disk File's bytes (or none, when it's gone) and the bytes at the last exchange, it returns the new app bytes (if they change), the bytes to write to the Disk File (if any), the new last-exchanged bytes, or that the tie has ended. It merges with the existing per-Element `merge_drawings` against the last-exchanged state; the Disk File unchanged since the last exchange means the app copy is written; nothing changed means nothing is written. Bound to Swift through UniFFI and to the web through the hand-written wasm bindings.
- **Same-file check by Item ID.** Opening a file whose Item ID belongs to a Drawing with a Disk File opens that Drawing; Import gets a fresh Item ID through the existing claim rule when its ID is taken.
- **The tie is Device state.** Per Drawing (by Item ID): the grant and the last-exchanged bytes. Web: the `FileSystemFileHandle` in IndexedDB (handles can only be kept there), the bytes in OPFS outside the Context folder. Apple: a security-scoped bookmark (as `ICloudGrant`) and the bytes in the app's support folder, never in Documents, never in the Sync state.
- **When to exchange.** After every autosave of a tied Drawing; when a tied Drawing is opened; when the app comes to the front (web: the tab becomes visible or the window focused; Apple: scene phase active) for the open Drawing. Gallery listing does not read Disk Files. No polling, no file watching.
- **Open Drawing.** Changes from the Disk File reach the open Drawing through the existing live merge used for Cloud Backing (keeping the Elements being edited), not as undo steps.
- **Web.** Feature-detected on `showOpenFilePicker`/`showSaveFilePicker`; without them the folder menu shows Import… only and Save a Copy… stays a download. Pickers use `startIn: "downloads"` and the Drawing's name as `suggestedName`. Permission is checked with `queryPermission` before each exchange; a lapsed one shows the "Allow saving to …" action, whose click calls `requestPermission` and then exchanges. The keyboard shortcuts are caught only while a Drawing is open. The current Save As becomes Save a Copy….
- **Apple.** The existing Save As… (a one-off `fileExporter`) becomes Save a Copy… on ⌘S; Save As… is new on ⇧⌘S, Open… on ⌘O, Import… without a shortcut. The apps declare `.excalidraw` as a document type with the Editor role and an Alternate handler rank, and handle file URLs where they handle `penta://` links. File access goes through security-scoped access and file coordination, so files in other providers (iCloud Drive, git clients) are read and written safely. A file inside the app's `Drawings` folder opens that Drawing; one inside the Cloud Provider's folder is Imported with a notice.
- **Names.** Open… and Save As… name the Drawing after the file (the next free name if taken); later renames don't touch the Disk File.
- **Ending a tie.** Stop Saving to File, Delete (local or by Sync), a missing Disk File, and Save As… of another Drawing onto it end the tie and drop its Device state; none of them touches the file.
- **UI.** A folder button beside New Drawing with Open… and Import…; a badge on tied Gallery cards; "Saved to <file>" and Stop Saving to File in the main menu; the Mac window subtitle. All four actions are Commands.

## Testing Decisions

- Test behaviour through the highest seam, never internals: what ends up in the app copy and the Disk File for given inputs.
- **Core (Rust, in the source file):** the exchange function covers: nothing changed; only the app changed; only the Disk File changed; both changed (merged per Element, written to both, `appState` merged against the last exchange); Disk File gone; Disk File not a Drawing; no Item ID in the Disk File (gets it, one write); byte-identical output when no Scene change. Prior art: the merge tests beside `merge_drawings`.
- **Web (vitest):** the Gallery/DrawingStore over `MemoryStorage` with a fake Disk File (an in-memory handle with permission state): Open, Import, Save As, Save a Copy, autosave writes, exchange on open and on focus, lapsed permission then allowed, missing file, Delete leaves the file, Stop Saving, same-file by Item ID, names. Prior art: `Gallery.test.ts`, `DrawingStore.test.ts`; browser tests for the real File System Access calls only where a fake can't stand in (prior art: `OpfsGallery.browser.test.ts`). Hidden actions without the API.
- **Apple (XCTest):** the store and Gallery with temporary folders as Disk Files: the same cases, plus a file in the app's `Drawings` folder and in the Cloud folder, and the bookmark surviving a relaunch. Prior art: `DrawingStoreTests`, `AutosaveTests`, `DroppedFilesTests`. One UI test for the menu items and shortcuts on the Mac.

## Out of Scope

- Live file watching (Chrome's `FileSystemObserver`, `NSFilePresenter`).
- Disk Files for other Contexts (Notes, Tasks, Books).
- A Disk File in Safari or Firefox, or a fallback for them.
- Opening `.excalidraw` files from the OS in the web app (PWA file handlers).
- Renaming the Disk File when the Drawing is renamed.
- Trimming images used only by erased Elements from Disk Files.
- Folders kept in step (a whole project folder of Drawings).

## Further Notes

- Glossary: **Disk File**, **Open**/**Save As**, **Import**/**Save a Copy** in the Drawings glossary; Sync stays the Cloud Provider's word.
- Expected diff noise in a project: one `"id"` line when a file is first Opened; `source`, `appState` keys and `id` can flip when excalidraw.com and penta edit the same file in turn.
