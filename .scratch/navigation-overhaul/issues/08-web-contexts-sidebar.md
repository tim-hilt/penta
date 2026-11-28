# 08: Web Contexts sidebar

Spec: .scratch/navigation-overhaul/spec.md
**ADRs:** none

**What to build:** At phone widths the bottom Context tab bar goes; each Context's top bar has a sidebar button at the top left that opens the Context list full screen, with Settings at its bottom, and picking an entry closes it. No custom swipe gesture. On wide screens the sidebar stays, with Settings pinned to its bottom instead of among the Contexts. Settings still opens today's dialog. Resizing switches layouts without a reload.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Phone layout follows the existing phone media query, without script
- [x] The list closes on picking a Context or Settings; the selected Context is marked
- [x] An open Drawing still hides the bar and the sidebar button
- [x] Checked in a browser at wide and phone widths
- [x] `.scratch/contexts/spec.md` stories 6 and 21 marked superseded by this spec
