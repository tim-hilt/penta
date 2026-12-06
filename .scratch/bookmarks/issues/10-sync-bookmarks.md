# 10: Sync Bookmarks

Spec: .scratch/bookmarks/spec.md
**ADRs:** ADR-0011, ADR-0020, ADR-0029, ADR-0031, Bookmarks ADR-0002

**Status:** done

**Blocked by:** 04, 05, 06, 07

**What to build:** Cloud Backing Syncs a `Bookmarks` Context folder (`penta/Bookmarks` with the Cloud Provider) with a merge hook of its own:
- `.md` files merge per field: Title and Tags take the side changed since the base, or the newer change; Drop Article wins over a body on the other side
- state files merge as Books' do, per Highlight and Comment, with deletions recorded; Reading Progress follows the latest reading
- images transfer unmerged; Delete wins over edits elsewhere
- two Bookmarks with the same normalised Address but different Item IDs, Saved on two Devices before Syncing, merge into the older one: Tags united, Markup united, the Article kept from whichever has one

Apple's Sync runner includes the folder, and progress and status cover it with the other Contexts.

- [x] End-to-end tests with two Device folders against one directory storage: a Bookmark with images and Cover arriving; Title rename against Tag change; Highlights on both sides; Drop Article against new Markup; Delete against an edit; the same Address on both Devices
- [x] Drawings, Tasks, Notes and Books Sync unchanged
- [x] `make check` passes
