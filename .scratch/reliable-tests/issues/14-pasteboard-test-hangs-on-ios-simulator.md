# 14: `anImageIsCopiedAsTheTypeItIsStored` hung for 60 s in a full `make test-ios`

Spec: .scratch/reliable-tests/spec.md
**ADRs:** none

**What to build:** Found in issue 12: in 1 full `make test-ios` run on the M1 the test hit the 60 s limit (`StoredImageTests.swift:64`); alone it passed 3×. Probably the simulator's pasteboard service stalling, as with the HEIC decoder in issue 06. Find where it blocks (`UIPasteboard.withUniqueName`, `copy` or `data(forPasteboardType:)`); if it is the simulator, disable it there with the reason, as in 06.

**Blocked by:** 15, 16

**Status:** ready-for-agent

- [x] Disabled on the iOS simulator with the reason (hung in 2 of 3 full runs).
- [x] Where it blocks is found, confirming the simulator is at fault.
- [ ] `make test-ios` passes 3 times in a row. Only this is left, also for issues 15 and 16; no code change is expected. (Before 16: pass, fail, pass; the failure was the video test.) File any other failure in `.scratch/`.

## Comments

**Where it blocks.** Re-enabled with timestamps between the steps, the test hung in the first full `make test-ios`, its only failure:

```
PBPROBE start   0.000
PBPROBE unique  0.053   UIPasteboard.withUniqueName()
PBPROBE copied  0.058   StoredImage.copy
                        pasteboard.data(forPasteboardType:) never returned; 60 s limit
```

`StoredImage.copy` is a plain `setData` with no lazy item provider, so no app code runs during the read: it waits on the simulator's pasteboard service. The probe was removed and the test is disabled on the simulator again.
