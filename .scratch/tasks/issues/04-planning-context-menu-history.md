# 04: Planning, context menu and History

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0021, ADR-0022

**What to build:** Each row has a context menu, opened by right click or long press, with Make Active (in the Backlog) or Move to Backlog (in the Active list). The app records a History per Device: when each Task was created, made Active and moved to the Backlog, by Item ID and time only, in a log file per Device and month inside the `Tasks` folder. Each Device gets a Device ID for this, kept on the Device only.

**Blocked by:** 01

**Status:** done

- [x] `penta-base` generates a Device ID once per Device; it is kept on the Device and never Synced
- [x] The store makes a Task Active and moves it to the Backlog, tested
- [x] History lines `<time> <event> <id>` for `created`, `made-active` and `moved-to-backlog` are appended to `Tasks/.history/<device>-<yyyy-mm>.log` (tested, including the month rollover)
- [x] History lines hold no Title, Tag or other content
- [x] Apple rows have a native context menu with Make Active / Move to Backlog
