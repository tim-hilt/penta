# BookmarksModelTests cover identity flaked once

`apple/pentaTests/BookmarksModelTests.swift:44` (`await model.cover(of: saved) === cover`) failed in one full `make test` run after the command-menu 05 commit, which touches no Apple code, and passed in the next four. Suspect: `cover(of:)` caches in an `NSCache`, which may evict at any time under the parallel suite's memory pressure. Status: needs-triage
