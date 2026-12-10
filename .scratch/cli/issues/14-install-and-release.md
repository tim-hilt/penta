# 14: Install and release

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0043

**What to build:** Settings on the Mac gets a button that links the app's executable into a `PATH` folder as `penta`, so `penta` works in any terminal. `make` builds standalone release archives for macOS and Linux.

**Blocked by:** 02

**Status:** in-review

- [x] Settings (Mac only) links the executable into a `PATH` folder and tells the user where, or why it couldn't
- [x] `penta` through the link runs CLI mode with the app's Tasks
- [x] A `make` target builds standalone archives for macOS and Linux
- [x] The README's install section names both ways in a few lines
- [x] `make check` passes
