# 08: Split the Tasks view file by concern

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** none

**What to build:** Point 4. The Tasks view file (26 types) becomes three files: the list (list view, rows, group headings, drop handling, sort menu, closed toast), the sheets (new Task, edit Task, the edit form, Blocked by) and quick actions. Types stay private to their file where they can. This is a pure move: nothing on screen changes.

**Blocked by:** 04 (it changes the Blocked by section)

**Status:** ready-for-agent

- [ ] No file holds more than one of the three concerns
- [ ] `TasksUITests` pass
- [ ] `make screenshot SCREEN=tasks` and `SCREEN=task` look as before on mac, iPad and iPhone
- [ ] `make check` passes
