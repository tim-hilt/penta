# 04: Article images and embeds

Spec: .scratch/bookmarks/spec.md
**ADRs:** ADR-0029, Bookmarks ADR-0001, Bookmarks ADR-0002

**Status:** done

**Blocked by:** 03

**What to build:** An Article keeps its images. Extraction lists the images the Article uses (relative and `srcset` addresses resolved). The client downloads them, and Save keeps them beside the Bookmark as `<random-id>.<ext>` and rewrites the Article's references to those files. An image that fails to download is dropped from the Article without failing the Save. Videos, embeds and iframes become a link where they stood. The Reader shows the images inline from the kept files, offline too. While the page and its images download, the Save sheet shows progress. Delete takes the images with it.

- [x] Extraction tests: `img`, `srcset`, `picture`, relative addresses, videos, iframes and embeds as links
- [x] Store tests: images kept and referenced; missing ones dropped; Delete removes them
- [x] Reader shows images inline offline
- [x] `make check` passes
