# 03: Rename reaches Notes and Bookmarks

Spec: ../spec.md
**ADRs:** ADR-0035, ADR-0045

**Status:** ready-for-agent

**Blocked by:** 01, 02

**What to build:** Renaming a Tag in Settings also renames it on every Note and Bookmark that carries it, on Apple and on the web. The new name takes the old one's place among each Item's Tags.

- [ ] The Notes and Bookmarks stores each get `rename_tag_everywhere`, beside `remove_tag_everywhere`, and neither raises Relevance.
- [ ] The single `rename_tag` call in both bindings takes the Tasks, Notes and Bookmarks stores and runs in a fixed order: the Tags file first, then every Context. The UI never orders these steps itself.
- [ ] After a Rename, the Notes and Bookmarks models on Apple and the web show the new name.
- [ ] A bindings test shows one call reaching Tasks, Notes and Bookmarks.
- [ ] `make check` passes.
