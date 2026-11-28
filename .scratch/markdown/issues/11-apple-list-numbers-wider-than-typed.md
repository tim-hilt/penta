# 11: Apple shows the typed number when the rendered one is wider

Spec: .scratch/markdown/spec.md
**ADRs:** ADR-0028

**Status:** needs-triage

**Blocked by:** None

**What's wrong:** `MarkdownStyler` draws a rendered list number through `MarkerDisplay`, which can only swap characters one for one. When the number to show has more digits than the typed one (the tenth item of `1.` `1.` …), it gives up and shows the typed `1.`. The web draws numbers with CSS and is fine. Found in review.

- [ ] Rendered numbers show from the list's first whatever their width on Apple (story 29), e.g. by hiding the typed marker and drawing the number beside it
