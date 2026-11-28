# 08: Filters on the web

Spec: .scratch/filters/spec.md
**ADRs:** ADR-0024

**What to build:** The web app offers what tickets 02–04 give on Apple: a Filters entry last in the Tasks bar; the Filters list with counts, reorder by dragging and both empty states; create and edit with Title and Query, inline errors, Tag suggestions after `@`, the input rules and unknown Tags marked; Delete confirmed with a native `<dialog>`; a Filter's Tasks with Active's rows, actions and plain "+".

**Blocked by:** 03, 04

**Status:** done

- [x] The wasm bindings expose the Filters API used on Apple
- [x] Web model tests (prior art: the Tasks model tests) cover create, edit, Delete, reorder, counts, a Filter's Tasks and Query checking
- [x] Filter rows reuse the existing Task rows and row drag
- [x] Checked by eye with the web screenshot script

_Note: checked by eye with `SCREEN=filters|filter make screenshot DEVICE=web`. Dragging inside a Filter already saves the Filter's own order (`moveInFilter`); Favorites and the bar's Favorite entries are left to 09._
