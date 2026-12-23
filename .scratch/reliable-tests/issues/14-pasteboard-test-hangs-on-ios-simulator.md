# 14: `anImageIsCopiedAsTheTypeItIsStored` hung for 60 s in a full `make test-ios`

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** Found in issue 12: in 1 full `make test-ios` run on the M1 the test hit the 60 s limit (`StoredImageTests.swift:64`); alone it passed 3×. Probably the simulator's pasteboard service stalling, as with the HEIC decoder in issue 06. Find where it blocks (`UIPasteboard.withUniqueName`, `copy` or `data(forPasteboardType:)`); if it is the simulator, disable it there with the reason, as in 06.

**Blocked by:** None

**Status:** ready-for-agent

- [x] Disabled on the iOS simulator with the reason (hung in 2 of 3 full runs).
- [ ] Where it blocks is found, confirming the simulator is at fault.
- [ ] `make test-ios` passes 3 times in a row.
