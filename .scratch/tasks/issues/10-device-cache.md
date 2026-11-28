# 10: Device cache

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0021

**What to build:** The app launches as fast with years of Closed Tasks as on day one. Each Device remembers every Task file's id, `state`, Parent and Title until the file's modification date changes, so launch reads only changed files and keeps only Open Tasks in memory. The cache stays on the Device.

**Blocked by:** 05

**Status:** done

- [x] Listing an unchanged folder reads no Task file (tested)
- [x] A file changed or added outside the app is read and listed; a removed one disappears (tested)
- [x] Closed Tasks are not held in memory after launch
- [x] The cache is never Synced
