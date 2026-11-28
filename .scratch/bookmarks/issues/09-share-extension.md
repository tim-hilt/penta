# 09: Share extension on iOS, iPadOS and macOS

Spec: .scratch/bookmarks/spec.md
**ADRs:** Bookmarks ADR-0001

**Status:** in-review

**Blocked by:** 04, 05

**What to build:** A Share extension for iOS, iPadOS and macOS. From Safari it takes the page's live HTML through a JavaScript preprocessing file, so pages behind the user's logins keep their Article, and it works offline. From other apps it takes a URL and downloads it, as the Add button does. It shows the same Save sheet (Title, Tags, Article toggle, progress) and Saves through the core into the app's Bookmarks folder without opening the app, staying within the extension's memory limit. An already Saved Address shows that Bookmark and offers Add Article if it has none. The app shows the new Bookmark when it comes to the foreground.

- [ ] Saving from Safari on iphone, ipad and mac keeps the Article of a logged-in page (needs a device and a developer account)
- [x] Saving from Safari while offline keeps the Article
- [x] A duplicate Address offers Add Article instead of a second Bookmark
- [ ] The extension's memory stays within the limit on a large page (needs a device)
- [x] `make check` passes
