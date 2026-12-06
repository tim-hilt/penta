# 16: Web keeps an Article's SVG images

Spec: .scratch/bookmarks/spec.md
**ADRs:** ADR-0029

**Status:** ready-for-agent

The web Save hands downloaded images to the core as they are; the core keeps only PNG, JPEG, GIF and WebP, so an SVG (e.g. on https://knlb.dev/essays/surrender) is dropped from the Article. The Apple apps draw SVGs to PNG at twice their size with WebKit (`apple/penta/Bookmarks/SVGRenderer.swift`).

Do the same in `web/src/bookmarks/BookmarksModel.ts`: draw the SVG as an `<img>` from a `data:` URL (a blob URL taints the canvas for a `foreignObject`) onto a canvas, sized by its viewBox when it has no absolute width, at most 4096 px long, and keep the PNG.

## Comments
