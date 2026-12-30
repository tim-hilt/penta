# 42: URLSessionSenderTests fail intermittently under a full run

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0048

**Status:** needs-triage

During ticket 14, a full `make test` failed once (trust error -9813 on a loopback TLS server) and a full `make test-ios` failed once (`sendsPropfindMkcolAndMoveWithTheirHeadersAndBody`, "Time limit was exceeded: 60 seconds"). Both pass alone and on the next run. Unrelated to Rust changes.

Review of tickets 11–15: `aBodyOfSeveralHundredMegabytesNeverFillsMemory` failed once in the parallel suite (135 MB growth of the process footprint, which other tests add to). Its bound is now half the body, which still proves the body is never held whole. The two failures above remain open.

Ticket 40: `sendsPropfindMkcolAndMoveWithTheirHeadersAndBody` timed out in two full `make test-ios` runs in a row (it passes alone, `ONLY=pentaTests/URLSessionSenderTests`), so it is no longer rare.
