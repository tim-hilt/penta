# 06: Apple: every list is a Filter

Spec: .scratch/lists-and-sort/spec.md
**ADRs:** ADR-0024, ADR-0025

**What to build:** User stories 1, 3, 5 and 12–16 on Apple. The bar shows the Favorites in the Filters list's order, then the Filters list. Each Device still opens its last list; if that list is gone, it opens the first Favorite, or the Filters list when there are none. Creating a Task no longer asks Active or Backlog. "Move to Backlog" and "Make Active" leave the context menu.

**Blocked by:** 05

**Status:** done

- [x] The bar on Mac, iPad and iPhone has no Active or Backlog entries of its own
- [x] The last list falls back to the first Favorite, then the Filters list
- [x] No Active or Backlog choice, and no planning actions anywhere
- [x] Check the layout by eye with `make screenshot SCREEN=tasks` for each DEVICE
- [x] `make check` passes
