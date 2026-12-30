# 43: Font and text-metric tests fail on the iPad Pro simulator (iPadOS 26)

Spec: .scratch/zero-dependencies/spec.md

**Status:** needs-triage

`make test-ipad` (ticket 40, 2026-12-30): `CanvasReferenceTests` (`text`, `fonts`), `TextEditingTests.theTextViewIsSetInTheTypefaceOfTheFontAtEveryZoom`, `TypefaceTests` (`normalTextIsSetInSanFranciscoAtTheSpacingOfBodyText`, `aTextViewSetsEveryFontAsWideAsTheCanvasMeasuresIt`) fail on text widths and reference images, and `ReaderEPUBViewTests.codeKeepsItsSizeAtAnotherTextSize` times out after 60 s. Ticket 40 changed no Swift or Rust code, so these fail without it; probably the system font of iPadOS 26 differs from the Mac's.

The iPad UI tests `CommandMenuUITests` (`testCommandKAgainAndAClickOutsideCloseTheMenu`, `testPullDownOpensTheMenuOnlyAtTheTopOfTheList`, `testTheSidebarFieldOpensTheMenu`) and `FilterPullDownUITests.testPullDownOpensTheCommandMenu` also hang past 1 minute.
