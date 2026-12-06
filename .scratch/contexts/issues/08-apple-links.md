# 08: Apple links: `penta://`

Spec: .scratch/contexts/spec.md
**ADRs:** none

**Blocked by:** 04, 06

**Status:** done

**What to build:** Links of the form `penta://<context>` and `penta://<context>/<id>` open the app on that Context or Drawing, through the navigation model. Unknown Contexts are ignored; unknown Item IDs show the Context's Gallery.

- [x] The `penta` URL scheme is registered
- [x] Links switch Context and open Drawings by Item ID, also at launch
- [x] Unknown Contexts and Item IDs handled as described
- [x] Covered by the navigation model's unit tests
