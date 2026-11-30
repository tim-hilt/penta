# 07: Apple tracer: ⌘K panel on Mac and iPad

Spec: ../spec.md
**ADRs:** ADR-0001, ADR-0017

**Status:** ready-for-agent

**Blocked by:** 01

**What to build:** The Command Menu is exposed through UniFFI. On the Mac and iPad, a "Command Menu" item with ⌘K in the Go menu opens a floating panel about 600 pt wide over a dimmed window, from anywhere (Drawing, Reader, Task sheet included). Typing finds Items as on the web; the search runs on a background task cancelled by the next keystroke. Opening an Item goes through the `pkm://` routing and closes the panel.

- [ ] ⌘K opens and closes the panel; Escape and a click outside close it; it opens empty, field focused
- [ ] Arrow keys and Return open an Item; a click or tap does too
- [ ] A stale query's results are never shown; typing never lags
- [ ] VoiceOver reads kind, Title and snippet, and announces the result count
- [ ] Model tests (prior art: `TasksModelTests`) for inputs and cancelling
- [ ] UI test: ⌘K, type, Return opens a Note
- [ ] Checked by eye with `make screenshot` on mac and ipad, light and Dark
- [ ] make check passes
