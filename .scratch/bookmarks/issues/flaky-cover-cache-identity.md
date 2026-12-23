# Flaky: aSavedPageIsListedWithTheTitleTheUserGave

**Status:** done

Fixed in `.scratch/reliable-tests` issue 12: the test compares the covers' widths, not their identity.

Failed once in a full `make test` (`BookmarksModelTests.swift:44`: `await model.cover(of: saved) === cover`), passed in 5 reruns (4 suite-only, 1 full). Unrelated to the Tasks split.

Suspect: `BookmarksModel.covers` is an `NSCache`, which may evict at any time (memory pressure while the suite runs in parallel with WebContent), so the second `cover(of:)` decodes again and returns another `CGImage`. Not reproduced, so unconfirmed. Fix idea: assert the cached behaviour without relying on eviction-free `NSCache` (e.g. count decodes), or pin the cache in tests.
