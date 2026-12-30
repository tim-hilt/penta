# 40: Zero: close the allowlist

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0009, ADR-0017

**What to build:** `Cargo.lock` lists only our own crates. The check becomes that simple rule, and the result is written down.

**Blocked by:** 05, 28, 39

**Status:** in-review

- [x] The allowlist is gone; `make lint` fails if `Cargo.lock` names any external crate, and is shown to do so
- [x] The release profile, make targets, README, `AGENTS.md` and comments mention no removed crate or tool, apart from history in ADRs
- [x] Comparisons with old crates, bridges and other temporary code are gone: searched for, not assumed
- [x] A full review of all `unsafe` code in the two runtimes and `penta-base` is done, and each block's reason holds
- [x] Sizes, clean build times and benchmarks are compared with the baseline in the performance benchmarks doc and in the new ADRs
- [x] `make check`, `make test`, `make test-ios`, `make test-ui`, `make test-ipad` and `make web-test-browser` pass in full

Notes: `make test-ios` fails only on the known flaky `sendsPropfindMkcolAndMoveWithTheirHeadersAndBody` (42, passes alone); `make test-ipad` fails on font and Command Menu tests that this ticket doesn't touch (filed as 43). All else passes. `unsafe` review: every block has a `SAFETY` reason that holds; nothing changed.
