# 06: Web: set Group by and see Groups

Spec: .scratch/group-by/spec.md
**ADRs:** ADR-0014, ADR-0027

**What to build:** Tickets 03 and 05 in the web app. The bindings expose Group by. The Filter dialog gets the Group-by field, with Tag suggestions and inline errors. A Grouped Filter shows the Tasks without a Group first, then one heading per Tag in its Tag Color, with empty Groups kept. Drags in Grouped Filters stay off until ticket 07.

**Blocked by:** 03, 05

**Status:** done

- [x] The web app behaves as the Apple app does after tickets 03 and 05
- [x] Model tests cover Groups reaching the view and the Group-by check
