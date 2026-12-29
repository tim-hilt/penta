# 01: The dependency policy, its check and the baseline

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0009, ADR-0012, ADR-0016, ADR-0017, ADR-0043

**What to build:** A system-wide ADR states the policy: nothing that ships has dependencies, what counts as platform, and what follows for the standalone CLI and HTTP (see the spec's "ADRs"). `make lint` compares the external crates in `Cargo.lock` with a committed allowlist. `make sizes` builds what ships and prints its sizes, so that every later ticket reports the same numbers.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The ADR is written (next free number, 0048 today) and ADR-0012, ADR-0016, ADR-0017 and ADR-0043 say that they are amended by it
- [ ] `make lint` fails when `Cargo.lock` has an external crate that is not on the list, and also when the list names one that is gone, so the list can only shrink; both messages name the crate
- [ ] Dev and build dependencies count too
- [ ] `make sizes` prints the release size in bytes of the Mac executable, the Share extension, the iOS app and its `.ipa`, and the web app's `.wasm` and JavaScript, raw and gzipped; it takes the same path as the release builds
- [ ] The baseline is recorded in the performance benchmarks doc, with date, commit and machine
- [ ] `make check` passes
