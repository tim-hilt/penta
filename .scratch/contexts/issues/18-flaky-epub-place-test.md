# 18: Flaky EPUB place test

**Status:** needs-triage

`ReaderEPUBViewTests.theChapterOfThePlaceGrowingAboveItAfterOpeningKeepsThePlace` failed once in the full iOS suite, then passed when its suite ran alone. The paragraph was reported 1508 pt from the top, far outside the 2 pt tolerance, so the view's scroll position after the chapter above grows is timing-dependent.

Reproduce: run the full iOS suite (`make test-ios`) and watch `ReaderEPUBViewTests`.
