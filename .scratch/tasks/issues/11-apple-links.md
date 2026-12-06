# 11: Apple links

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0019

**What to build:** `penta://tasks` opens the Tasks Context and `penta://tasks/<id>` opens that Task's sheet. A link to a Task that doesn't exist lands on the Active list.

**Blocked by:** 02

**Status:** done

- [x] `penta://tasks/<id>` opens the Task in its sheet, over its list
- [x] An unknown id opens the Active list
- [x] Covered by the existing app-link tests
