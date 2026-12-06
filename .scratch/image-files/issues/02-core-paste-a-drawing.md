# 02: Core: paste a `.excalidraw` document

Spec: .scratch/image-files/spec.md
**ADRs:** ADR-0009

**What to build:** Pasting at a point takes a `.excalidraw` document besides Excalidraw's clipboard JSON, so that a client can paste the Drawing out of an Image File as Elements.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] `paste`/`paste_at` with a `.excalidraw` document add its non-deleted Elements around the point and select them
- [ ] Ids already in the Scene are renamed, as for clipboard JSON, so pasting the same document twice gives two copies; bindings, Labels and groups follow the renamed ids
- [ ] The document's files used by the pasted Elements are added
- [ ] One undo step; returns `false` for any other text, as today
- [ ] Tests in the source file beside the clipboard tests
