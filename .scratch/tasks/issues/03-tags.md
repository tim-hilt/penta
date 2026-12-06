# 03: Tags

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0021

**What to build:** In the Task sheet the user adds and removes Tags. As they type, a list of existing Tags matching the prefix is shown to pick from, and a Tag that doesn't exist yet is created just by using it. Characters outside `a-z`, `0-9`, `-` and `/` are refused as they are typed, with a short hint. Rows show the Tags below the Description, in an even fainter colour, by name, with no icon.

**Blocked by:** 02

**Status:** done

- [x] `penta-base` validates Tags: only `a-z`, `0-9`, `-`, `/`; non-empty; no leading or trailing `/`; no `//`; no length limit (tested)
- [x] The store adds and removes Tags, refuses invalid ones, and stores them as a block list
- [x] The store lists the known Tags by prefix; a Tag no Open or Closed Task carries is not listed
- [x] The Task sheet shows the suggestion list and refuses forbidden characters with a hint
- [x] Rows show Tags below the Description, in the tertiary colour, without an icon
