# 02: A Filter's Tasks come as Groups

Spec: .scratch/group-by/spec.md
**ADRs:** ADR-0024, ADR-0025, ADR-0027

**What to build:** A prefactor with no visible change. The call that lists a Filter's Tasks is replaced by one that returns its Groups, each a Tag (or none) with its rows. Until Group by exists, every Filter returns exactly one Group, with no Tag, holding today's rows in today's order. The bindings, the Apple app and the web app move to the new call, and `filter_rows` is removed.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Every Filter returns a single Group without a Tag, with the rows and order it showed before
- [x] The Apple app and the web app show and drag Filters exactly as before
- [x] `make check` passes, and the Swift and web tests pass
