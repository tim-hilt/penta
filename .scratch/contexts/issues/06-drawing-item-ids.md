# 06: Item IDs for Drawings

Spec: .scratch/contexts/spec.md
**ADRs:** ADR-0003, ADR-0009

**Blocked by:** 03

**Status:** done

**What to build:** Every Drawing has an Item ID for life. `penta-base` creates Item IDs: 12 lowercase base32 characters from the random generator. A Drawing keeps its Item ID in a top-level `"id"` property of its `.excalidraw` file; a Drawing listed without one (dropped in, or re-saved by excalidraw.com) gets one written, and of two Drawings with the same Item ID (a copy made in Finder) the newer file gets a new one. Both clients open and track Drawings by Item ID; the name stays the file name. A new ADR records Item IDs.

- [x] Item ID creation and parsing in `penta-base`, tested for shape and uniqueness over many IDs
- [x] New Drawings get an Item ID on both clients; renames keep it
- [x] Drawings without an Item ID or with a duplicate get one when listed, on both clients, tested in the Drawing store tests
- [x] A Drawing with an Item ID still opens on excalidraw.com
- [x] ADR: Item IDs
