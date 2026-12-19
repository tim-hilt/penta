# 09: Routing from outside to the Window in front

Spec: .scratch/multiple-windows/spec.md
**ADRs:** ADR-0046

**What to build:** What reaches the app from outside is handled by exactly one Window: the one in front, which is the key Window on Mac and the foreground-active one on iPad. That covers:
- `penta://` links
- taps on due notifications
- Bookmarks and Books handed over by the Share extension
- `.excalidraw` files opened from Finder or Files

Each follows the one-Window-per-Item rule: if the Item is open in another Window, that one comes to the front.

**Blocked by:** 08

**Status:** ready-for-agent

- [ ] Unit test: a link with several Window states acts in the one in front only.
- [ ] Unit test: a link or notification tap to an Item open in another Window brings that Window forward and leaves the front one unchanged.
- [ ] A Share handoff and an opened file show in the Window in front, once.
- [ ] Existing link, Share and file-opening tests pass; `make check` passes.
