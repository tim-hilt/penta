# 07: Web: each Group in its own Manual order

Spec: .scratch/group-by/spec.md
**ADRs:** ADR-0014, ADR-0027

**What to build:** Ticket 04 in the web app. Rows drag within their own Group, and the move passes that Group to the core.

**Blocked by:** 04, 06

**Status:** done

- [x] Drags behave as on Apple after ticket 04; a drop outside the row's Group is impossible
- [x] A model test covers the Group being passed with a drag
