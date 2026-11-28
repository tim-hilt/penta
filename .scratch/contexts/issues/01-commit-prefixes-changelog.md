# 01: Commit prefixes and changelog

Spec: .scratch/contexts/spec.md
**ADRs:** none

**Blocked by:** None (can start immediately)

**Status:** done

**What to build:** Releases get their version and notes from the commit history: `feature:`, `feature!:`, `fix:` and `chore:` prefixes drive the next version and the changelog, as the agent instructions already say.

- [x] A changelog configuration generates release notes grouped by prefix and the next version from the commits since the last tag
- [x] A make target prints the next version and the changelog without changing anything
- [x] The app's version comes from the git tag where it is set today
- [x] `make check` passes
