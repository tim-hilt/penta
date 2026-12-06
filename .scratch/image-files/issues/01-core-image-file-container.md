# 01: Core: Image File container and the Drawing of a scope

Spec: .scratch/image-files/spec.md
**ADRs:** ADR-0041, ADR-0009, ADR-0007, ADR-0014

**What to build:** The core can put a Drawing into a PNG and get it out again, in the format excalidraw.com writes with "Embed scene", without zlib of its own: clients hand it deflated bytes and inflate what it hands back. The editor gives the `.excalidraw` document of an Export scope, so that an Image File embeds exactly what its picture shows. Both are bound to Swift (UniFFI) and the web (wasm-bindgen).

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Putting deflated Drawing bytes into a PNG adds one `tEXt` chunk `application/vnd.excalidraw+json` before `IEND` with `{"version":"1","encoding":"bstring","compressed":true,"encoded":…}` as Latin-1 text; the picture's chunks are unchanged and every CRC is valid
- [ ] Putting a Drawing into an Image File replaces the embedded one, leaving one such `tEXt` chunk (excalidraw.com reads the first)
- [ ] Getting the Drawing out reports compressed bytes, a plain document (`compressed:false` or the legacy unencoded chunk), or none (not a PNG, no chunk, broken JSON)
- [ ] A committed fixture exported by excalidraw.com with "Embed scene" is read, and its inflated bytes are a Drawing
- [ ] The editor's Drawing of the Selection holds the selected Elements, their Labels, containers and group members as export draws them, and the files they use; of the Scene, the whole Drawing
- [ ] Both are callable from Swift and from the web; tests sit in the source files
