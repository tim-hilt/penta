# 06: `new` with Quick Add, flags and `--json`

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0021, ADR-0037

**What to build:** `penta tasks new "Call mum p1 @family tomorrow 18:00"` reads Quick Add Shortcuts as the app does. `--description`, `--priority`, `--tag` (repeatable), `--due`, `--parent` and `--blocked-by` (repeatable) set fields and override Shortcuts. `--json '<object>'` or `--json -` (stdin) creates from the Task object without `id`.

**Blocked by:** 04

**Status:** ready-for-agent

- [ ] Shortcuts in the Title set Priority, Tags and Due date as in the app's Quick Add
- [ ] Flags override what Shortcuts set
- [ ] Tags put on the new Task raise their Relevance
- [ ] `--parent` makes the Task its Parent's last Subtask; an unknown Parent or Blocker is a failure
- [ ] `--json` accepts the Task object without `id`, inline or from stdin; unknown fields or wrong types are a usage error
- [ ] A Title empty after Shortcuts is refused (exit 2) and no Task is made
- [ ] `make check` passes
