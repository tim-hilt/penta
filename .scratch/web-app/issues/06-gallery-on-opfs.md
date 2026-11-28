# 06: Gallery on OPFS with autosave and thumbnails

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0003

**Blocked by:** 05

**Status:** done

**What to build:** The web app opens to the Gallery: all Drawings of this Device with thumbnail and name. The user creates, opens, renames, duplicates and deletes Drawings with the native app's naming rules; every change autosaves; a Drawing reopens at the viewport it was left at; going back returns to the Gallery. Drawings are plain `.excalidraw` files in the Origin Private File System, and the first save asks the browser for persistent storage.

- [x] Drawing store ported from the Swift `DrawingStore` (naming of new Drawings, distinct names on rename and duplicate, per-Drawing caches for thumbnail and viewport, delete removes caches) on a small storage interface with an OPFS and an in-memory implementation
- [x] Gallery ported from the Swift `Gallery`/`GalleryView`, with accessible controls
- [x] Autosave as on Swift; viewport saved per Drawing
- [x] `navigator.storage.persist()` requested on the first save
- [x] Thumbnails rendered offscreen with the production renderer and cached, port of `ThumbnailRenderer`/`Thumbnails`
- [x] `?sample` keeps using temporary storage
- [x] Node tests ported from `DrawingStoreTests`, `GalleryTests`, `AutosaveTests` against the in-memory storage; browser tests that OPFS files are plain `.excalidraw` and survive a reload
