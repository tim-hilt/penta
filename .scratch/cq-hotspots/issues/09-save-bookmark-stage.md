# 09: Save Bookmark sheet: one stage instead of six flags

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** none

**What to build:** Point 4. The Save Bookmark sheet's draft, saved, invalid, working, progress and adding-failed state becomes one stage value. Moving between stages is a pure, unit-tested function. Each stage's sections are a small view of their own, and the confirm button (Save, Done or Next) switches on the stage. The text fields' own state stays separate. The user sees exactly what they see today.

Stage shape (from the spec): `address(invalid) | working(progress?) | draft(SaveDraft) | saved(Bookmark, addingFailed)`.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Unit tests (test first): invalid address; draft with Keep Article preset from the Article; existing Bookmark with and without a `found` handler; Add Article succeeding and failing
- [ ] Impossible combinations (a draft and a saved Bookmark at once) can't be represented
- [ ] Checked by eye in the simulator: address, draft, existing and Add Article, also from the share extension
- [ ] `BookmarksModelTests` pass
- [ ] `make check` passes
