# Attachments: Images and Videos in Descriptions and Bodies

Status: ready-for-agent
**ADRs:** ADR-0044, ADR-0029, ADR-0026, ADR-0035, ADR-0043, ADR-0028

## Problem Statement

A Task can only hold a picture if it is pasted into the Description, and a Video can't be added at all. On the iPhone and the iPad, the photo or recording that a Task is about (a broken part, a receipt, a screen recording of a bug) can't be attached from the library. A HEIC photo is stored as a PNG several times its size. An agent using the `penta` CLI sees `![](ab12cd34ef56.jpg)` in a Description but has no idea where that file is, so it can't look at what the user attached. Notes have the same gaps.

## Solution

Descriptions and Bodies hold **Attachments**: **Images** and **Videos**, inline and kept beside their Task or Note, the same way Images are kept today. An **Attach** button in the editor opens the system Photos picker for photos and videos. Paste and drag-and-drop accept Videos as well as Images. In the editor, a Video shows its first frame with a play button and its length, and tapping it plays it full screen with native controls, so you can check you attached the right one. A Closed or Deleted Task takes its Attachments with it, as Images already do. In the CLI, `show` and `list` list each Task's Attachments as absolute paths that agents can read. The CLI never adds Attachments. The web app shows and attaches both kinds.

## User Stories

### Attaching

1. As an iPhone user, I want an Attach button in a Task's Description editor, so that I can add a photo or video from my library without copy and paste.
2. As a user, I want Attach to open the system Photos picker for both photos and videos, so that I pick from what I already know.
3. As a user, I want the Photos picker to need no Photos permission, so that I'm never asked to give the app my whole library.
4. As a user, I want to pick several photos and videos at once, so that I attach a batch in one go.
5. As a user, I want each picked Attachment to go in at the cursor on a line of its own, so that it lands where I'm writing.
6. As a user, I want Attachments added with no cursor in the Description to go at its end, so that nothing lands in a random place.
7. As a user, I want several picked Attachments to come in in the order I picked them, each on its own line, so that the Description reads in my order.
8. As a user, I want to paste a Video into a Description, as I already can an Image, so that copying from another app works.
9. As a Mac user, I want to drop a video or picture file from Finder into a Description, so that I can attach files that aren't in Photos.
10. As an iPad user, I want to drag a photo or video from Photos or Files into a Description, so that split view works for attaching.
11. As a user, I want a video file in a format other than MP4 or MOV refused with a short message, so that I know why nothing was attached.
12. As a user, I want the same Attach, paste and drop in a Note's Body, so that Notes and Tasks work the same.
13. As a user, I want the New Task sheet to take Attachments too, so that I can attach while creating a Task.

### Storage

14. As a user, I want a Video kept byte for byte, never transcoded or shrunk, so that I get back exactly what I attached.
15. As a user, I want a HEIC photo stored as a high-quality JPEG, so that it takes little space and shows everywhere.
16. As a user, I want PNG, JPEG, GIF and WebP still kept byte for byte, so that nothing changes for pictures that already work.
17. As a user, I want other picture formats (TIFF, SVG…) still stored as PNG, so that they show everywhere.
18. As a user, I want no size limit on Attachments, so that a long recording still attaches.
19. As an Obsidian user, I want an Attachment written as `![](<id>.<ext>)` beside the Task or Note, so that Obsidian shows Images and Videos too.

### Viewing a Video

20. As a user, I want a Video in the Description shown as its first frame with a play button and its length, so that I recognise it at a glance.
21. As a user, I want tapping a Video to play it full screen with the system's controls, so that I can check it's the right one.
22. As a user, I want the full-screen player closed with the system's usual gesture or button, so that I'm back in the Description where I was.
23. As a user, I want a Video whose file hasn't Synced yet shown as a placeholder, as with Images, so that the Description still makes sense.
24. As a user, I want a Video's first frame to show without the whole file loading into memory, so that a long Video doesn't slow the editor.

### Removing and Deleting

25. As a user, I want Backspace to remove a Video as one block, as for an Image, so that removing it is one keystroke.
26. As a user, I want a removed Attachment's file Deleted once no Task's Description (or Note's Body) shows it any more, so that space is freed.
27. As a user, I want a Task's Attachments Deleted when I Close it as Done or Rejected, once the Revert toast is gone, so that nothing is left behind.
28. As a user, I want Revert to bring a Closed Task back with its Attachments, so that a mistaken Close costs nothing.
29. As a user, I want the Attachments of a cancelled New Task sheet Deleted, so that an abandoned Task leaves nothing behind.
30. As a user, I want a Deleted Note's Attachments Deleted unless another Note shows them, so that Notes clean up the same way.
31. As a user, I want an Attachment that another Task still shows kept when one Task is Closed, so that nothing another Task needs disappears.

### Sync

32. As a user, I want Videos Synced to my other Devices like Images, unmerged, so that I see them everywhere.
33. As a user, I want a Video that arrives before the Task showing it kept, so that a Sync in progress never loses it.

### CLI

34. As an agent, I want `penta tasks show <id> --json` to include `attachments`, the absolute paths of the files the Description shows, so that I can open them without knowing where the Tasks folder is.
35. As an agent, I want `penta tasks list --json` to include the same `attachments` for each Task, so that one call gives me everything.
36. As a user, I want `penta tasks show <id>` to list the Attachments' paths under the Description, so that I can open them from the terminal.
37. As an agent, I want `attachments` described in `penta tasks schema` as output only, so that I know not to send it.
38. As an agent, I want `attachments` sent in `new --json` or `edit --json` ignored or refused like `subtasks`, so that the CLI never adds Attachments.
39. As an agent, I want `show --markdown` to print the file exactly as stored, so that round trips with `edit --markdown -` keep working.
40. As an agent, I want removing a reference with `edit --description` or `--markdown -` to Delete the file once nothing shows it, as in the app, so that the CLI frees space too.
41. As an agent, I want `done` and `reject` to Delete the Closed Tasks' Attachments at once, so that the CLI and the app agree.
42. As an agent, I want an Attachment that is referenced but not on this Device yet left out of `attachments`, so that every path I get exists.

### Web

43. As a web user, I want Videos in a Description played with the browser's own controls, so that I can check them as in the app.
44. As a web user, I want an Attach button with a file picker for images and videos, so that I can attach from a computer without the app.
45. As a web user, I want paste and drop of Images and Videos into a Description and a Body, so that the web app works like the app.
46. As a web user, I want a HEIC file I attach stored as JPEG when the browser can decode it, and refused otherwise, so that what's stored always shows.

## Implementation Decisions

- **One Attachment module in `penta-base`, shared by Tasks and Notes.** The current Image formats module grows into it:
  - It tells the kind and extension from the first bytes: PNG, JPEG, GIF, WebP as Images, MP4 and MOV (ISO base media `ftyp` brands) as Videos. It reports none for anything else.
  - It decides whether a file name is an Attachment's (`<id>.<ext>` with a kept extension).
  - It finds the Attachment targets of a Markdown text, replacing `image_targets`.
- **The Markdown core recognises a Video.** A `![](<target>)` whose target has a Video extension is a Video block instead of an Image block. `insert_image` becomes the insertion of any Attachment reference (on a line of its own, caret after it). Both are exposed through UniFFI and the hand-written wasm bindings.
- **The Tasks and Notes stores.** Adding, reading and releasing Images become adding, reading and releasing Attachments. Adding takes the bytes and accepts any kept format. Closing, Deleting, cancelling a New Task sheet and releasing use the Attachment targets, so Videos follow the existing rules unchanged. Notes recognise Video files beside them as they recognise Images today (not "ignored files").
- **Large files.** Adding a Video copies it from a file URL into the store rather than through an in-memory byte array, so a long recording never sits in memory. The store gets a call that adds from a path, beside the one that adds bytes. Reading a Video for playback uses its file URL, never its bytes.
- **Apple.**
  - The editor's Image source becomes an Attachment source (add from bytes or a file, URL of a reference).
  - Storing a picture: HEIC goes to JPEG at high quality through ImageIO, other non-web formats go to PNG as before.
  - The Attach button opens `PhotosPicker` for images and videos, with multiple selection, loading Videos as files. It sits in the Description editor (Tasks, including the New Task sheet) and the Body editor (Notes).
  - A Video block shows a poster frame from `AVAssetImageGenerator` and its length, made off the main thread and cached per reference. Tapping it presents AVKit's full-screen player. Backspace removes it as one block, as for an Image.
  - Paste and drop accept the movie types (MP4, QuickTime) beside images.
- **Web.**
  - `DescriptionImages` becomes the Description's Attachments, shared by Tasks and Notes. Videos show as `<video controls preload="metadata">` from a blob URL.
  - An Attach button opens a file input accepting `image/*,video/mp4,video/quicktime`.
  - HEIC is converted to JPEG through the canvas when the browser decodes it, and refused otherwise. Other non-web pictures go to PNG as before.
- **CLI.**
  - The Task object gains `attachments`: output only, an array of absolute paths of the Attachments its Description shows that exist on this Device, in the order they appear.
  - `show` text prints them under the Description.
  - `tasks schema` documents the field as output only. Input that contains it is treated as input with `subtasks` is.
  - There is no command to add or read Attachments. The shape only grows, per the CLI spec's stability rule.
- **No size limit, no transcoding, no camera capture** (ADR-0044).

## Testing Decisions

- **Test behaviour at the highest seam:** which files end up beside the Tasks or Notes, which references end up in the text, what the CLI prints. Never test internals.
- **Core (Rust, in the source files).**
  - Attachment module: MP4 and MOV told by their bytes; other video containers refused; file names; targets of a text with mixed Images and Videos. Prior art: the tests in the base `images` module.
  - Markdown: a Video reference parses as a Video block, and insertion puts it on a line of its own. Prior art: the `image_targets` and `insert_image` tests.
  - Tasks store: an added Video is kept byte for byte; adding from a path copies the file; Close plus commit Deletes a Task's Video; Revert keeps it; a Video another Task shows stays; release Deletes an unreferenced one. Prior art: the Tasks store's `images` tests and its Close/commit tests.
  - Notes store: the same, plus a Video beside a Note isn't ignored. Prior art: the Notes store's `images` tests.
  - CLI: `show` and `list` with `--json` list absolute, existing paths in order, and leave out missing files; text `show` lists them; `schema` marks the field output only; `--markdown` stays byte-exact; `done` Deletes the Attachments. Through the CLI's entry point with a temporary-folder Host only. Prior art: the CLI crate's tests.
- **Apple (Swift Testing).**
  - Storing: HEIC becomes JPEG; web formats and Videos stay byte for byte; other formats become PNG. Prior art: `StoredImageTests`.
  - Inserting several picked Attachments at the cursor, in order. Prior art: `InsertImagesTests`.
  - `TasksModelTests` and `NotesModelTests` for release on cancel and on removal.
  - One UI test: a Task with a Video shows the poster, and tapping it presents the player.
- **Web (vitest).**
  - The Attachments module with fake files: a Video shows as `<video>`, and a HEIC converts or is refused. Prior art: `DescriptionField.browser.test.ts`, `TaskFiles.test.ts`.
- **Fixtures.** Small committed MP4 and MOV files (a few frames) and a HEIC photo.

## Out of Scope

- Attaching from the CLI, and a CLI command that prints an Attachment's bytes.
- Taking a photo or video with the camera from inside the app.
- Saving or sharing an Attachment out of the app (the files are visible in Files and Finder).
- Transcoding, downscaling or trimming Videos, and any size limit.
- Inline playback inside the Description.
- Attachments other than Images and Videos (PDFs, audio, arbitrary files).
- Bookmarks' and Books' content.
- A general sweep of unreferenced Attachment files (ADR-0029).

## Further Notes

- **Mac prompt for agents.** An agent reading an `attachments` path inside the app's container on the Mac triggers macOS's one-time "access data from other apps" prompt for its terminal app. Unattended agents (cron, launchd, SSH) can't answer it and are refused. The standalone Linux build has no such prompt.
- **Glossary.** **Attachment**, **Image** and **Video** are in the Tasks and Notes glossaries. Code names should follow them: `add_attachment`, `attachment_targets`.
- **Obsidian.** Obsidian plays `![](x.mp4)` embeds. MOV playback there depends on the platform's codecs.
