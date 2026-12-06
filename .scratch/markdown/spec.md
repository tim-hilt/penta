# Markdown in a Task's Title and Description, edited in Live Preview

Status: ready-for-agent
**ADRs:** ADR-0001, ADR-0014, ADR-0020, ADR-0021, ADR-0026, ADR-0028, ADR-0029

## Problem Statement

A Task's Title and Description are plain text. The user can't emphasise a word, write a list, keep a code snippet readable, link to a page or paste a screenshot. Markdown typed by hand shows up as raw markers in the sheet and in every list. Obsidian shows Markdown rendered and reveals the markers only on the line being edited, and the user wants the same here.

## Solution

- The **Title** takes **Inline formatting**: Emphasis `*…*`, Strong `**…**` and Code `` `…` ``. It shows formatted everywhere, and raw only while its field is focused.
- The **Description** is Markdown text, edited in **Live Preview**. Every line is rendered except the line with the caret, which shows its raw Markdown. A fenced code block shows raw as a whole while the caret is anywhere inside it.
- The supported subset is:
  - headings `#`–`###`
  - Inline formatting
  - `- ` and `N. ` lists, nested by indentation
  - links `[text](url)`
  - **Images** `![](…)`
  - fenced code blocks and quotes `> `

  Anything outside it stays as literal text.
- Lists continue on Return. Tab and Shift-Tab indent and outdent.
- ⌘B, ⌘I and ⌘E toggle Inline formatting on the selection.
- Pasting or dropping a picture adds an **Image**. It's stored beside the Task, shown inline, and Deleted along with the Task or once no Description shows it any more.
- Task rows show the Title formatted, and the Description's first line with Inline formatting and without block markers.

## User Stories

### Title

1. As a user, I want `*word*` in a Title shown as emphasis, so that I can stress a word.
2. As a user, I want `**word**` in a Title shown as strong, so that the important part stands out.
3. As a user, I want `` `code` `` in a Title shown in a monospaced font, so that commands and identifiers read as such.
4. As a user, I want the Title formatted in every Task row, so that lists show what I meant.
5. As a user, I want the Title formatted in Subtask rows, the Parent line and Blocker names too, so that a Title looks the same wherever it appears.
6. As a user, I want the Title field to show raw Markdown while focused and formatted otherwise, so that I can edit markers but read the result.
7. As a user, I want headings, links and images in a Title to stay literal text, so that a Title stays one plain line.
8. As a user, I want Shortcuts still picked out in a formatted Title, so that Quick Add keeps working.
9. As a user, I want `` `p1` `` or `` `@work` `` inside Code to stay text, so that I don't need to Ignore it.
10. As a user, I want `*@work*` to still add the Tag, so that formatting never hides a Shortcut.
11. As a user, I want a Title with unmatched markers like `2 * 3` to stay as typed, so that ordinary text isn't mangled.

### Description: Live Preview

12. As a user, I want my Description rendered as Markdown, so that it reads like a Note.
13. As a user, I want the line with the caret to show its raw Markdown, so that I can see and edit the markers.
14. As a user, I want every other line rendered, so that the Description reads clean while I write.
15. As a user, I want a fenced code block shown raw as a whole while the caret is inside it, so that I can edit code without lines jumping.
16. As a user, I want headings `#`, `##` and `###` shown larger and bold, so that I can structure long Descriptions.
17. As a user, I want quotes `> ` shown indented and faded, so that cited text is set apart.
18. As a user, I want fenced code blocks shown monospaced on a tinted background, so that code is readable.
19. As a user, I want links `[text](url)` shown as their text in the link color, so that URLs don't clutter the Description.
20. As a user, I want clicking or tapping a rendered link to open it, so that I can follow it in one step.
21. As a user, I want to edit a link by putting the caret on its line with a click elsewhere or the arrow keys, so that I can still change it.
22. As a user, I want Markdown outside the subset to stay literal text, so that nothing I type is lost or misread.
23. As a user, I want the file to keep my text exactly as typed, so that other editors (Obsidian) read the same Markdown.
24. As a user, I want the Description to grow with its content and the sheet to scroll, so that long Descriptions and Images fit.
25. As a user, I want Live Preview in the New Task, New Subtask and edit sheets, so that it works wherever I write a Description.
26. As a user, I want Live Preview on Mac, iPad, iPhone and web alike, so that it works the same everywhere.
27. As a user, I want rendered text to follow Dark mode, so that it stays legible.

### Description: lists

28. As a user, I want `- ` items shown as bullets, so that lists look like lists.
29. As a user, I want `N. ` items shown numbered from the list's first number, so that `1.` `1.` `1.` reads 1, 2, 3.
30. As a user, I want Return on a `- ` item to start a new `- ` item at the same indentation, so that I can keep listing.
31. As a user, I want Return on `3. foo` to start `4. `, so that numbered lists continue.
32. As a user, I want Return on an empty item to remove its marker, so that I can end the list.
33. As a user, I want Tab and Shift-Tab to indent and outdent an item by two spaces, so that I can nest lists.
34. As a user, I want later items never renumbered while I type, so that the raw text stays what I typed.

### Description: format shortcuts

35. As a user, I want ⌘B, ⌘I and ⌘E to wrap the selection in `**`, `*` or `` ` ``, so that I can format without typing markers.
36. As a user, I want the same shortcut to remove the markers when they're already there, so that it toggles.
37. As a user, I want these shortcuts in the Title too, so that formatting works the same in both fields.
38. As a user, I want them on Mac, iPad with a keyboard and web, so that every keyboard has them.

### Description: Images

39. As a user, I want to paste a picture into a Description, so that I can keep screenshots with the Task.
40. As a user, I want to drop a picture file into a Description, so that I can add one from Finder or Files.
41. As a user, I want the Image shown inline at most at the editor's width, so that it fits.
42. As a user, I want the Image line to show `![](…)` when the caret is on it, so that I can delete or move it like text.
43. As a user, I want PNG, JPEG, GIF and WebP kept byte for byte, so that quality isn't lost.
44. As a user, I want TIFF or HEIC stored as PNG, so that the web app can show them.
45. As a user, I want Images in the Tasks folder beside the Task files, so that Obsidian finds them too.
46. As a user, I want Images on every Device through Cloud Backing, so that a screenshot pasted on the Mac shows on the iPhone.
47. As a user, I want a Closed Task's Images Deleted once Revert is gone, so that nothing is left behind.
48. As a user, I want Revert to bring back a Task with its Images, so that taking back a Close loses nothing.
49. As a user, I want a Deleted Task's Images Deleted, so that Delete leaves no trace.
50. As a user, I want an Image whose reference I removed Deleted when the sheet closes, so that it doesn't pile up.
51. As a user, I want undo inside the sheet to bring a removed Image back, so that a slip costs nothing.
52. As a user, I want an Image still shown by another Task kept, so that copying `![](…)` between Tasks is safe.
53. As a user, I want Images pasted into a New Task sheet I cancel Deleted, so that a cancelled Task leaves nothing behind.
54. As a user, I want an Image that has Synced before its Task kept, so that Sync never loses a picture.
55. As a user, I want pasting a picture into the Title ignored, so that a Title stays text.

### Copy and paste

56. As a user, I want pasting rich text to paste only its plain text, so that the Description holds no stray HTML.
57. As a user, I want copying a selection to copy the raw Markdown, even from rendered lines, so that what I paste elsewhere keeps its formatting.
58. As a user, I want a copied Image to paste as its `![](…)` reference, so that two Tasks can share one picture.

### Rows

59. As a user, I want a row's Description line to show the first text line with Inline formatting and without `#`, `- `, `N. ` or `> `, so that the preview reads clean.
60. As a user, I want rows never to show Images, so that lists stay compact.
61. As a user, I want a Description that starts with an Image to preview its first text line, so that the row still says something.

### Accessibility

62. As a VoiceOver user, I want rendered Inline formatting, headings, links and Images announced, so that I know the structure.

## Implementation Decisions

- **A deep Markdown module in `penta-base`** (ADR-0028), hand-written with no dependencies, so that Notes can reuse it. It does no I/O, and its interface is:
  - **parse a Description**: returns block spans (heading level, list item with marker and number shown, quote, code fence, Image with target, paragraph) and inline spans (emphasis, strong, code, link with target). Each span carries its own range and the ranges of its markers, so the clients can hide markers on rendered lines and show them on the raw line.
  - **parse a Title**: Inline formatting only. Everything else is literal.
  - **the raw range for a caret**: the line, or the whole fenced code block, that the caret is in.
  - **Return at a position**: the edit to apply. It continues a `- ` or `N. ` item at the same indentation, removes the marker of an empty item, or is a plain line break.
  - **indent or outdent the items in a range**: an edit adding or removing two spaces.
  - **toggle Inline formatting on a range**: an edit that wraps the range in markers, or removes them when the range is already wrapped.
  - **the row preview**: the first text line, as text plus inline spans with every marker stripped, skipping Image-only and empty lines.
  - **the Image targets** referenced in a text.
- **Rendered list numbers** count up from the list's first number, as in CommonMark. The text is never renumbered.
- **Ranges cross the bindings in UTF-16 code units**, as Quick Add's do. The core converts.
- **Quick Add**: text inside a Code span is never a Shortcut. Shortcuts are found before formatting, so a Shortcut inside emphasis still counts. The Title it reports keeps the Markdown markers, and markers left with nothing between them are dropped.
- **Images in the Tasks store** (ADR-0029):
  - **add an Image** takes its bytes and returns its reference. PNG, JPEG, GIF and WebP are written as they are, as `Tasks/<random-id>.<ext>`. Anything else is converted to PNG by the client before it calls in, since decoding is platform work.
  - **release Images** takes the references a sheet started with or added, and Deletes those that no Task's Description references any more. The edit sheet calls it on close. The New Task sheet calls it on Cancel and on Add.
  - **Closing** a Task (once Revert is gone) and **Deleting** a Task release the Images in its Description.
  - There is never a sweep of every unreferenced Image.
  - **reading an Image** by reference, for the clients to show.
- **Sync**: the Tasks merge hook treats Image files as items that are transferred without merging, like Book Files (ADR-0020). Task files still merge three-way. A Description edited on two Devices keeps the newer one whole (ADR-0021).
- **Bindings**: the Markdown module and the Image operations are exposed in `penta-bindings` (UniFFI) and in the hand-written wasm bindings (ADR-0014).
- **Apple Description editor**: one shared `MarkdownEditor` wrapping `UITextView`/`NSTextView` (TextKit 2), styled from the parsed spans. Rendered lines hide markers, and the raw range shows them. Images are drawn as `NSTextAttachment`s. Paste and drop are handled. Rich text is pasted as plain text. Return, Tab, Shift-Tab, ⌘B, ⌘I and ⌘E go through the core edits. Links open on tap or click. The editor grows with its content. It replaces `DescriptionField` in every sheet.
- **Apple Title**: the existing SwiftUI `QuickAddField` adds Inline formatting styles to its `AttributedString`, raw while focused, and handles ⌘B, ⌘I and ⌘E.
- **Web Description editor**: a `contenteditable` element whose model is the Markdown string. After each edit it re-renders styled spans and `<img>` elements (blob URLs read from the Tasks folder) from the parsed spans, and restores the caret. Pasting inserts plain text. The keyboard handling is the same as on Apple. The web Title field gains the same Inline formatting.
- **Rows** on Apple and web render the Title from **parse a Title**, and the Description line from **the row preview**.

## Testing Decisions

- **Test external behavior through the module interfaces only.** A test gives a text (and a caret, range or position), then checks the spans or edit that come back, never the parser's internals.
- **Markdown module** (`penta-base`, tests in the source file). Cover:
  - every block and inline kind, and their marker ranges
  - unmatched markers and syntax outside the subset staying literal
  - Title parsing ignoring block syntax
  - the raw range on a plain line and inside a code fence
  - Return continuing `- ` and `N. ` with indentation, and ending a list on an empty item
  - indent and outdent
  - toggling each Inline formatting on and off
  - the row preview skipping Images and empty lines
  - Image targets
  - rendered numbers from `1.` `1.` `1.` and from `3.`
  - UTF-16 ranges with emoji
- **Quick Add** (`penta-tasks`): Shortcuts inside Code stay text, Shortcuts inside emphasis count, and the Title keeps its markers. Prior art: the existing Quick Add tests.
- **Tasks store** (`penta-tasks`, on a temporary folder):
  - add an Image (the file and its reference)
  - release Images that are still referenced or unreferenced
  - Close and Delete releasing Images, and Revert keeping them
  - an Image without a referencing Task surviving every operation but release

  Prior art: the store's Close tests.
- **Sync**: Image files are items that are transferred, not merged. Prior art: the merge hook tests in `penta-tasks`.
- **Apple and web**: thin model tests only (`TasksModelTests`, `TasksModel.test.ts`) showing that the sheets call add and release Images. No parsing tests in the clients. Check by eye with `make screenshot SCREEN=task` in light and Dark mode on mac, ipad and iphone.

## Out of Scope

- Tables, checkboxes `- [ ]`, `* ` and `N) ` lists, HTML, footnotes, headings below `###`
- A formatting toolbar, or buttons above the iPhone keyboard
- An Image picker button, downscaling or resizing Images
- Converting pasted HTML or RTF to Markdown
- Links between Items (the App's **Link**)
- Notes, which will reuse the editor later
- Merging Descriptions edited on two Devices line by line

## Further Notes

- The `MarkdownEditor` and the Markdown module are meant to be the Notes editor later. Keep anything Task-specific (Images in `Tasks/`, release) outside them, behind what the sheet passes in.
- Glossary terms: **Inline formatting**, **Description**, **Image** (Tasks glossary).
