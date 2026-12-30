# 42: URLSessionSenderTests fail intermittently under a full run

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0048

**Status:** needs-triage

During ticket 14, a full `make test` failed once (trust error -9813 on a loopback TLS server) and a full `make test-ios` failed once (`sendsPropfindMkcolAndMoveWithTheirHeadersAndBody`, "Time limit was exceeded: 60 seconds"). Both pass alone and on the next run. Unrelated to Rust changes.
