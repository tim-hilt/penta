# 14: Install and release

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0043

**What to build:** Settings on the Mac gets a button that links the app's executable into a `PATH` folder as `penta`, so `penta` works in any terminal. `make` builds standalone release archives for macOS and Linux.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Settings (Mac only) links the executable into a `PATH` folder and tells the user where, or why it couldn't
- [ ] `penta` through the link runs CLI mode with the app's Tasks
- [ ] A `make` target builds standalone archives for macOS and Linux
- [ ] The README's install section names both ways in a few lines
- [ ] `make check` passes
