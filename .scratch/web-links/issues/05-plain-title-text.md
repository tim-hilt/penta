# 05: Titles with Web Links shown as plain text

Spec: .scratch/web-links/spec.md
**ADRs:** ADR-0028

**Status:** ready-for-agent

**Blocked by:** 04

**What to build:** Wherever a Title shows as plain text, a `[text](url)` shows as its text only: notifications, Command Menu results, window and navigation titles, the parent-Title marker, Sort by Title. The Command Menu finds a Title by its link text, not its address.

- [ ] Core: one plain-text function for Titles (the one the row preview uses) reduces links to their text. Tested
- [ ] Apple and web use it for every plain-text showing of a Title and for Command Menu matching and Sort by Title. Tested in the Command Menu model tests
