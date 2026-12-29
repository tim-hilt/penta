# 03: Remove the standalone CLI

Spec: .scratch/zero-dependencies/spec.md
**ADRs:** ADR-0043

**What to build:** `penta` exists only as a mode of the Mac app. The standalone binary, its archives and everything that only served them are gone, on macOS and Linux.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] The binary, its make targets, the archive script, the README's section and the `cargo-zigbuild` and zig requirements are gone
- [ ] `penta-cli` is a library only; the app's CLI mode keeps every command, its output, JSON and exit codes
- [ ] The host with its own folders and `0600` credentials file is compiled for tests only, under a name that says so
- [ ] Code that only served the standalone build (reading its environment, prompting where only it did) is removed; nothing unused is left behind
- [ ] The CLI's spec and tickets are left as history; the ADR carries the change
- [ ] `make check` passes, as do `CLIModeTests` and `CLIInstallerTests`
