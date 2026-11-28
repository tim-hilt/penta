# 05: Thumbnails for each appearance

Spec: .scratch/dark-mode/spec.md
**ADRs:** ADR-0010, ADR-0008, ADR-0007

**Blocked by:** 01 (Dark Canvas follows the system appearance)

**Status:** done

**What to build:** In dark mode, Gallery thumbnails show each Drawing as the dark Canvas would, with raster images unchanged. Thumbnails are cached once per appearance, in memory and in the `DrawingStore`'s thumbnail cache. After an appearance change, the Gallery never shows the other appearance's thumbnail.

- [x] The thumbnail `Editor` is set to dark mode when rendering a dark thumbnail
- [x] Cache entries are keyed by appearance as well as modification date; a dark thumbnail is rendered on first need
- [x] Switching appearance with the Gallery open shows the matching thumbnails
- [x] A changed Drawing invalidates both appearances' thumbnails as before
- [x] Covered by `ThumbnailsTests`
