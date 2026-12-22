# 09: Destructive red under 4.5:1 on many Theme backgrounds

Spec: ../spec.md

**Status:** needs-triage

Found by the contrast test of issue 01 (it prints the list). The destructive red (`#c92a2a` Light, `#e03131` Dark) is under 4.5:1 on the page of Penta Dark (4.15) and of most provided variants, Dark mostly 3.4-3.9. The spec keeps the red unthemed and says not to change colours silently.

- [ ] Decide: accept, lighten the Dark red for everyone, or tweak the failing backgrounds

## Comments

Themes are gone (ADR-0047). What is left to decide: the red on the Dark page (4.15:1).
