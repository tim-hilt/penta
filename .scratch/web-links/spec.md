# Web Links look and work the same in every text

Status: ready-for-agent
**ADRs:** ADR-0028

## Problem Statement

Web Links look and work differently from one text to the next. A Description or Note Body shows `[text](url)` in the accent colour: underlined on the web, not underlined on Apple. An Article's links are also accent-coloured. A Task or Note Title doesn't take links at all, so `[text](url)` shows up as raw text. A bare `https://…` is plain, unclickable text everywhere. Clicking a link in a Description opens the system browser, while clicking one in an Article opens it on a page inside the app. Turning a phrase into a link means typing the `[…](…)` syntax by hand.

## Solution

A **Web Link** is an address of a web page within a text, written `[text](address)` or bare. It is shown and handled the same way in Task Titles, Note Titles, Descriptions, Note Bodies and Articles:

- It's drawn in the text's own colour with a solid underline, never in the accent colour. An Item **Link** (`penta://…`) looks the same.
- A bare `http://` or `https://` address is a Web Link. Trailing punctuation is left out of it, the way GitHub-flavoured Markdown does it.
- A click or tap opens it on a page inside the app on Apple, and in a new tab on the web. An Item Link opens its Item.
- Where text shows raw, it's plain and not clickable: on a Description's or Body's caret line, and in a focused Title field.
- Pasting an address over a selection turns the selection into `[selection](address)`, one link per selected line.

## User Stories

### Look

1. As a user, I want Web Links drawn in the text's own colour, so that links don't make a text look like a colourful web page.
2. As a user, I want Web Links underlined, so that I can still tell which words are links.
3. As a user, I want Web Links to look the same in Titles, Descriptions, Note Bodies and Articles, so that I learn one look.
4. As a user, I want Web Links to look the same on Mac, iPad, iPhone and the web, so that the app feels like one app.
5. As a user, I want a Web Link in a heading, quote or list item to take that line's font and colour and still be underlined, so that it fits its surroundings.
6. As a user, I want a Web Link inside emphasis or strong text to keep that formatting, so that formatting and links combine.
7. As a user, I want an Item Link written in a text to look like a Web Link, so that every link in a text looks alike.
8. As a reader, I want a Comment in an Article to keep its dotted underline where it covers a Web Link, so that I can still see my Comment.

### Bare addresses

9. As a user, I want a bare `https://…` or `http://…` address in a text to be a Web Link, so that I don't have to write `[…](…)` to make it clickable.
10. As a user, I want a full stop, comma, semicolon, colon, exclamation mark, question mark or quote right after an address not to be part of the link, so that a link at the end of a sentence works.
11. As a user, I want a `)` after an address left out of the link unless it closes a `(` inside the address, so that "(see https://x.y)" works and so does a Wikipedia address with parentheses.
12. As a user, I want `www.example.com`, `mailto:` addresses and `<https://…>` left as plain text, so that only unmistakable addresses become links.
13. As a user, I want an address inside a code span or code block left as plain text, so that code shows exactly as typed.
14. As a user, I want the address inside a `[text](address)` not to become a second link, so that a link shows only its text.
15. As a user, I want Image and Video lines left as they are, so that their references don't turn into links.
16. As a reader, I want a bare address in an Article's text to be a Web Link, so that addresses a page only wrote out are clickable too.

### Titles

17. As a user, I want to write `[text](url)` in a Task Title, so that a Task can point to the page it's about.
18. As a user, I want a bare address in a Task Title to be a Web Link, so that a pasted address is clickable straight away.
19. As a user, I want Note Titles to take Web Links just as Task Titles do, so that both kinds of Title behave alike.
20. As a user, I want a Title's Web Link to show only its text when the Title isn't being edited, so that rows stay short.
21. As a user, I want a focused Title field to show a Web Link as typed, without underline and not clickable, so that I can edit it and a tap places the caret.
22. As a user, I want to tap a Web Link in a Task row's Title to open the page, so that I get there without opening the Task first.
23. As a user, I want a tap anywhere else on the Task row to open the Task as before, so that rows still work.
24. As a user, I want the Description preview under a Task row and the parent-Title marker to stay plain text, so that those secondary lines stay quiet.
25. As a user, I want notifications, Command Menu results, window and navigation titles and Sort by Title to use a `[text](url)` Title's text only, so that I never see link syntax there.
26. As a user, I want the Command Menu to find a Title by its link text and not by its address, so that I search for what I see.
27. As a user, I want Quick Add to take Web Links in the Title, so that I can capture a Task about a page in one go.

### Descriptions and Note Bodies

28. As a user, I want a bare address in a Description or Note Body underlined and clickable once rendered, so that links work without Markdown syntax.
29. As a user, I want a bare address on the caret's line to show plain and not be clickable, like a `[text](url)` there, so that I can place the caret in it to edit it.

### Opening

30. As a user on Apple, I want a Web Link in a Title, Description or Note Body to open on a page inside the app, as one in an Article does, so that I don't leave penta.
31. As a user on the web, I want a Web Link to open in a new tab, so that the app stays open.
32. As a user, I want an Item Link in a text to open its Item in the app, so that links between my Items work.
33. As a Mac or web user, I want the pointer to turn into a pointing hand over a Web Link, so that I can tell it's clickable.
34. As an iPhone or iPad user, I want a long press on a Web Link to show the system's link menu wherever the text view offers one, so that I can copy or share the address.
35. As a VoiceOver user, I want Web Links read out as links, so that I can find and activate them.

### Paste over a selection

36. As a user, I want pasting an address over selected text to turn the text into `[text](address)`, so that I can make a link without typing the syntax.
37. As a user, I want that to work in Task and Note Titles, Quick Add, Descriptions and Note Bodies, on Apple and on the web, so that it works wherever I write.
38. As a user, I want it to happen only when the clipboard, with surrounding whitespace ignored, is exactly one `http(s)://` address, so that ordinary pastes stay ordinary.
39. As a user, I want pasting an address with nothing selected to insert the bare address, which then shows as a Web Link, so that a plain paste still gives me a link.
40. As a user, I want a selection across several lines to become one link per line, all with the same address, so that each line still works on its own.
41. As a user, I want list, heading and quote markers in a multi-line selection to stay outside the links, so that the lines keep their structure.
42. As a user, I want lines whose selected part is empty or only whitespace, lies in code, is an Image or Video line, or overlaps an existing link left unchanged, so that wrapping never makes broken Markdown.
43. As a user, I want a line skipped if wrapping it wouldn't give exactly one link (for example, the text holds `]`, or the address has a space or an unbalanced `)`), so that I never get half a link.
44. As a user, I want an ordinary paste when no line can be wrapped, so that the paste still does something sensible.
45. As a user, I want one Undo to bring back exactly the text I had selected, so that a wrap I didn't want is easy to take back.
46. As a Mac user, I want Paste and Match Style to wrap as well, so that both pastes behave the same.
47. As a user, I want the caret placed after the last link once it's made, so that I can keep typing.

## Implementation Decisions

- **Finding links in the core (`penta-base` markdown module).** Bare Web Links are found where links already are, per ADR-0028, so that Apple and the web agree.
  - The Description parse reports bare addresses in its link list. A bare address's link span has no markers (text range = whole range), and its target is the address. So clients that already style, hide and click `LinkSpan`s get bare links without new code paths.
  - The Title parse gains links (both forms) using the same rules. It returns its Inline formatting and its links. A new result type replaces the plain span list, mirroring the Description parse result.
  - Article Text's link ranges also include the bare addresses in the Article.
- **Bare-address rule (core).**
  - Starts at `http://` or `https://`, case-insensitive. It must not directly follow a word character or `/`.
  - Runs to whitespace or `<`.
  - Trailing `.,;:!?'"` and `*` are trimmed, repeatedly. It ends where a `[text](target)` or code span begins, so links never overlap. A trailing `)` is trimmed only while the address has more `)` than `(`.
  - Not inside code spans, code fences, Image/Video lines, or a `[text](target)` (text or target).
  - `www.`, `mailto:` and `<…>` aren't recognised.
- **Plain Title text (core).** The function that gives a Title or line as plain text, which already reduces `[text](url)` to its text for the row preview, is used for every plain-text showing of a Title and for Command Menu matching.
- **Paste rule (core).** A new function next to the existing editing functions (`return_at`, `toggle_inline`, `shift_items`) takes the text, the selection (UTF-16) and the pasted string. It returns a `TextEdit`, or nothing for an ordinary paste. It does the wrapping per line, keeps markers outside, skips lines that can't be wrapped, and checks each result with the parser. It is exported through the bindings to Swift and to the web.
- **Apple styling.**
  - The Live Preview styler and the Title formatting stop relying on the text view's link colour. They set the link plus the text colour and a single underline. On UIKit/AppKit text views, the text view's link-text attributes are set to keep the text colour, so the system doesn't recolour.
  - The Reader's links get the same look. Comments keep their dotted underline, drawn over the link's.
- **Apple opening.** The Live Preview editor stops calling `UIApplication.open`/`NSWorkspace.open`. It opens links through the SwiftUI `openURL` environment action, which the app already routes to the in-app page sheet for `http(s)` and to `AppLinks` for `penta://`. SwiftUI `Text` in rows uses the same environment action. macOS shows the pointing-hand cursor over links.
- **Apple rows.** A Title's link in a Task row is a real link in the row's `Text`. The row's own tap target stays for everything else.
- **Apple paste.** The Title fields and the Live Preview editor intercept paste (including Paste and Match Style). When the core returns an edit, they apply it as one undoable change.
- **Web.**
  - The Description renderer already emits anchors for rendered links. The CSS for them uses `currentColor` and an underline instead of the accent colour, and a pointer cursor.
  - The Title renderer gains anchors from the Title parse. Row clicks on a Title's anchor open the link and don't open the Task.
  - Links open with `window.open(…, "_blank", "noopener,noreferrer")`, as the web Reader does.
  - The Description and Title fields call the core paste rule on `paste`.
- **Docs.** The glossaries and ADR-0028 are already updated: **Web Link** term, Titles take Web Links, Open Page opens inside the app.

## Testing Decisions

- Tests check behaviour that can be seen from outside: given a text, which ranges are links with which targets; given a text, selection and paste, which edit results; given a styled text, which attributes a range has; given a tap, what opens. Not how a function finds them.
- **Core (TDD, highest seam, most cases).** Unit tests in the markdown module. Prior art: the module's own tests for `links`, `broken_links_stay_literal`, `toggle_inline` and `return_at`. Cover:
  - `http`/`https` with mixed case; not `www.`, `mailto:` or `<…>`;
  - each trailing punctuation mark, and balanced versus unbalanced `)`;
  - addresses inside code spans, fences, link targets and Image/Video lines;
  - UTF-16 offsets around emoji;
  - Title links in both forms;
  - plain Title text;
  - Article Text bare links;
  - paste: single line, multiple lines with markers, each skip reason, no wrappable line, empty selection, whitespace around the clipboard, resulting selection.
- **Apple unit tests.** One styling test each for the Live Preview styler, the Title formatting and the Reader, covering both forms: text colour, single underline, link attribute, and plain on the raw line. Prior art: `MarkdownStylerTests`, `TitleFormattingTests`, `ArticleTextViewTests`.
- **Web unit tests.** The same for the Description renderer, the Title renderer and the paste handling. Prior art: `DescriptionField.browser.test.ts`, `TitleText.test.ts`, `QuickAddField.browser.test.ts`.
- **UI tests.** One per platform: tapping a Web Link in a Task row's Title opens the in-app page sheet on Apple, or a new tab on the web, and doesn't open the Task. Prior art: `TasksUITests`, `TasksView.browser.test.ts`.

## Out of Scope

- Turning a typed address into `[…](…)` automatically. Not wanted, so don't add it to the backlog.
- Fetching page titles for links.
- Web Links in Bookmark Titles.
- Links that span lines.
- Opening pages inside the app on the web; browsers block most pages from being framed.

## Further Notes

- The **Link** (between Items) and **Web Link** terms are distinct. Code comments and identifiers should follow the glossary.
- The Reader's Find already ignores link addresses, and the text of a bare Web Link is its address, so Find matches it.
