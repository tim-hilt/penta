# 10: Apple: `@tag` narrowing and recently opened Items

Spec: ../spec.md
**ADRs:** ADR-0001, ADR-0023

**Status:** in-review

**Blocked by:** 04, 07

**What to build:** Ticket 04 on Apple: `@tag` narrowing with Quick Add's Tag suggestions, and the empty query showing the creation Command and the recently opened Items, kept per Device.

- [x] Everything 04 checks, on Apple
- [x] make check passes

**Notes:** `@tag` narrowing and Tag suggestions come from the core and the Quick Add field the menu already uses. New: recents (`RecentItems`, per Device in `UserDefaults.look`) passed through `CommandOpened.recent`; `ContentView` records whichever Item is in front, from any entry. Not checked by eye; Docker-less `web-cgi-test` skipped.
