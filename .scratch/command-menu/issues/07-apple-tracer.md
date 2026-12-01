# 07: Apple tracer: ⌘K panel on Mac and iPad

Spec: ../spec.md
**ADRs:** ADR-0001, ADR-0017

**Status:** in-review

**Blocked by:** 01

**What to build:** The Command Menu is exposed through UniFFI. On the Mac and iPad, a "Command Menu" item with ⌘K in the Go menu opens a floating panel about 600 pt wide over a dimmed window, from anywhere (Drawing, Reader, Task sheet included). Typing finds Items as on the web; the search runs on a background task cancelled by the next keystroke. Opening an Item goes through the `pkm://` routing and closes the panel.

- [x] ⌘K opens and closes the panel; Escape and a click outside close it; it opens empty, field focused
- [x] Arrow keys and Return open an Item; a click or tap does too
- [x] A stale query's results are never shown; typing never lags
- [x] VoiceOver reads kind, Title and snippet, and announces the result count
- [x] Model tests (prior art: `TasksModelTests`) for inputs and cancelling
- [x] UI test: ⌘K, type, Return opens a Note
- [x] Checked by eye with `make screenshot` on mac and ipad, light and Dark
- [x] make check passes

**Notes:** Escape is wired (`onExitCommand` on Mac, a Cancel shortcut on iPad) but only ⌘K again and a click outside are covered by the UI test: XCUITest's Escape does not reach the iPhone simulator's field. Only Items are given so far; Commands come with 08.
