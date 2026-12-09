# ReaderRedrawTests times out after GestureHarnessTests

Status: needs-triage

`ReaderRedrawTests.changingThePageAppearanceSwitchesTheShownPagesAtOnce` passes alone but exceeds 60 s when run in one process after `GestureHarnessTests` (also on `a8d3e10`, before the Gallery Swipe):

```
make test-ios ONLY="pentaTests/GestureHarnessTests pentaTests/ReaderRedrawTests"
```

Likely cause: the harness keeps every window it made (`windows`), each with a whole `ContentView`, so later on-screen tests share the main thread with them.
