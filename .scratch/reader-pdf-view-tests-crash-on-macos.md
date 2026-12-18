# ReaderPDFViewTests crash on macOS 27.2.1

`make test` on macOS crashes the test host in `ReaderPDFViewTests` (also on `main` without local changes): `reader.autoScales = true` in `makeReader` (`apple/pentaTests/ReaderPDFViewTests.swift:844`) recurses through `-[PDFView PDFViewWillChangeScaleFactor:toScale:]` until the stack overflows (SIGSEGV in `objc_loadWeakRetained`). Every test of the suite is reported failed. Status: needs-triage
