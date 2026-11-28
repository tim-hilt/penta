# 11: Images

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0003, ADR-0008

**Blocked by:** 05

**Status:** done

**What to build:** Images in a Drawing show on the Canvas, with Excalidraw's placeholder while loading or when they cannot be decoded. The user inserts images through a file picker or by dropping them on the Canvas.

- [x] Image decoding (browser's own decoders) and GPU textures ported from `ImageDecoder`, `ImageTextures`, `ImagePlaceholder`
- [x] Insertion ported from `ImageImporter`/`CanvasImageInput` through the core's insert-image API
- [x] Reference images ported from `ImageRenderingTests`; Node tests ported from `ImageImporterTests`/`InsertImagesTests` where they test the client
