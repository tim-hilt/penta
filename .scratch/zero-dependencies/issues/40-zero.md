# 40: Zero: close the allowlist

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0009, ADR-0017

**What to build:** `Cargo.lock` lists only our own crates. The check becomes that simple rule, and the result is written down.

**Blocked by:** 05, 28, 39

**Status:** ready-for-agent

- [ ] The allowlist is gone; `make lint` fails if `Cargo.lock` names any external crate, and is shown to do so
- [ ] The release profile, make targets, README, `AGENTS.md` and comments mention no removed crate or tool, apart from history in ADRs
- [ ] Comparisons with old crates, bridges and other temporary code are gone: searched for, not assumed
- [ ] A full review of all `unsafe` code in the two runtimes and `penta-base` is done, and each block's reason holds
- [ ] Sizes, clean build times and benchmarks are compared with the baseline in the performance benchmarks doc and in the new ADRs
- [ ] `make check`, `make test`, `make test-ios`, `make test-ui`, `make test-ipad` and `make web-test-browser` pass in full
