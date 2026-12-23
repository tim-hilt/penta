# 09: Delete dialog, Dark Pages, photo and Video tests know the iPad

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** The remaining iPad failures seen in the baseline are fixed in the tests; the app is right in all of them.

**Blocked by:** 07

**Status:** ready-for-agent

- [ ] One shared check says whether a Delete dialog is at its row or cell: it touches or overlaps it, on any side. The Books delete test and `testAFullSwipeDeletesABookmarkAfterAsking` use it, and still fail for a dialog elsewhere.
- [ ] The Dark Pages test checks the text of a page in view on the device; the iPad shows one page at a time.
- [ ] The Photos picker test checks that the picker shows, not that the sheet's Add button is gone.
- [ ] The Video test scrolls and taps inside the Task's sheet. Confirm first why the sheet closes; if the app closes it wrongly, fix the app.
- [ ] The full swipe and Video tests each pass 20 times in a row on the iPad.
- [ ] The changed tests still pass on the iPhone.
- [ ] `make check` passes.
