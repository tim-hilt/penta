# 09: Order and Favorites on the web

Spec: .scratch/filters/spec.md
**ADRs:** ADR-0024

**What to build:** The web app offers what tickets 05–06 give on Apple: dragging inside a Filter gives it its own order; Favorites are marked in the Filters list; the bar reads Active · Backlog · Favorites · Filters and scrolls sideways when entries don't fit; the browser remembers the last list and opens Active if that Filter was Deleted.

**Blocked by:** 05, 06, 08

**Status:** done

- [x] The wasm bindings expose moving inside a Filter and setting Favorite
- [x] Web model tests cover moving in a Filter, bar entries and order, the last list and its fallback
- [x] Checked by eye with the web screenshot script at phone and wide widths

_Note: the bindings already had `moveInFilter` and `setFavorite` (tickets 05, 06, 08). Checked with `SCREEN=favorites make screenshot DEVICE=web` at 390 and 1280 wide._
