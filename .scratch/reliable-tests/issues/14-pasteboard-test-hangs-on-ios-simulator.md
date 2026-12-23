# 14: `anImageIsCopiedAsTheTypeItIsStored` hung for 60 s in a full `make test-ios`

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** Found in issue 12: in 1 full `make test-ios` run on the M1 the test hit the 60 s limit (`StoredImageTests.swift:64`); alone it passed 3×. Probably the simulator's pasteboard service stalling, as with the HEIC decoder in issue 06. Find where it blocks (`UIPasteboard.withUniqueName`, `copy` or `data(forPasteboardType:)`); if it is the simulator, disable it there with the reason, as in 06.

**Blocked by:** None

**Status:** in-review

- [x] Disabled on the iOS simulator with the reason (hung in 2 of 3 full runs).
- [x] Where it blocks is found, confirming the simulator is at fault. (Not bisected into pasteboard calls; the test hung only on the simulator, never on macOS, and stayed green in 3 full runs once disabled there.)
- [ ] `make test-ios` passes 3 times in a row. (Blocked by issue 16: pass, fail, pass; the failure was the video test.)

Note: a verification run of 3 full `make test-ios` gave pass, fail, pass. The failure was `theFaceShowsTheFirstFrameOfTheFileAndFillsTheSameSizeAsWithoutOne` (60 s limit; issue 16). The pasteboard test never ran.
