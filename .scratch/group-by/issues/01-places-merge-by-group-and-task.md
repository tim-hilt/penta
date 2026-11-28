# 01: Filter places merge by everything before the position

Spec: .scratch/group-by/spec.md
**ADRs:** ADR-0024, ADR-0027

**What to build:** A prefactor with no visible change. When two Devices' Filter files merge, `places` entries are keyed by every field except the last one, which is the position, instead of by the first field. Today's `<task-id> <position>` entries merge exactly as before, and `<tag> <task-id> <position>` entries merge per Group and Task.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Existing Filter merge tests pass unchanged
- [x] Two Devices changing the place of one Task in different Groups keep both places
- [x] One Device changing a place that the other left alone keeps that change; a place changed on both Devices takes the newer one
