# 07: One Gallery cell for Drawings and Books

Spec: .scratch/ui-coherence/spec.md
**ADRs:** none

**What to build:** Drawings and Books cells are captioned alike: the name left-aligned in subheadline, two lines at most, then one secondary caption line, the modified date for a Drawing and the Reading Progress for a Book. The Book's percentage badge on the Cover goes; its progress bar stays. Spec stories 32, 33.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Both Galleries use the same caption layout
- [x] A Book's caption line shows its Reading Progress; no badge on the Cover
- [x] Gallery and Books UI tests pass; both Galleries reviewed by screenshot
