# 07: Migration script

Spec: .scratch/manage-tags/spec.md
**ADRs:** ADR-0021, ADR-0023

**What to build:** The user runs `python3 scripts/migrations/migrate-tags.py <folder holding Tasks/>` over SSH on the Raspberry Pi holding the WebDAV data. It adds every valid Tag that a Task carries, grey, to `Tags/tags.json`, keeping the Tags and Tag Colors already there. It Removes invalid Tags from the Task files, changing only `tags` and `updated`. It prints how many Tags it added and how many Task files it cleaned. Rerunning it changes nothing. It is independent of the app.

**Blocked by:** 01 (which settles the Tags file format)

**Status:** done

- [x] Python 3.9+, standard library only; runs on macOS and Linux
- [x] Tag validity follows the same rules as `penta-base` (a-z, 0-9, `-`, `/`; non-empty; no leading or trailing `/`; no `//`)
- [x] Writes every file through a temporary file and a rename
- [x] Its usage text gives only the argument and what it changes
- [x] `unittest` tests inside the script, run with `--test` on temporary folders:
- [x]     - Tags added
- [x]     - existing Tag Colors kept
- [x]     - invalid Tags Removed
- [x]     - rerun changes nothing
- [x]     - files left untouched when nothing changes
- [x] Not wired into `make check`; no fixtures shared with the app
