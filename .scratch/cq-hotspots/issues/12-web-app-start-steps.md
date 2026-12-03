# 12: Web app start as named steps

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** ADR-0018

**What to build:** Point 4. The web app's start (about 238 lines in one function) becomes named steps: routing (including following an address), Contexts and Cloud Backing. Adding a Context to the web app then touches one step. Nothing the user sees changes.

**Blocked by:** 02 (it rewires Cloud Backing)

**Status:** ready-for-agent

- [ ] No step function is longer than about 80 lines; following an address is its own function
- [ ] `make web-test` and `make web-test-browser` pass
- [ ] `make check` passes
