# 05: Usability check: does the right edge steal full row swipes?

Spec: .scratch/context-edge-swipe/spec.md
**ADRs:** none

**What to build:** Five or more people use the build from 04 on Notes, Bookmarks and a Filter, deleting, rejecting and switching Context as they like. Watch for full swipes from the right edge (Delete, Reject) that switch Context by mistake, and for edge swipes meant to switch that reveal row actions instead. Record the findings and a decision under `## Answer`: keep the trailing edge rule, narrow its zone, or give rows the trailing edge back. A change to the rule is a new ticket.

**Blocked by:** 04

**Status:** ready-for-human

- [ ] Findings recorded per screen: accidental switches, failed switches
- [ ] Decision recorded, and the spec's table updated if it changes
