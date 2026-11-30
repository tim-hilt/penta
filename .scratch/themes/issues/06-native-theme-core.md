# 06: Native Theme core: palette, Settings cards, chosen Theme

Spec: ../spec.md
**ADRs:** ADR-0038

**Status:** ready-for-agent

**Blocked by:** 01

**What to build:** A Swift Theme table and derivation giving the same values as web, a palette environment value, the chosen Theme per Device, and Preview cards in Settings. Chrome, sheets and the accent are themed.

- [ ] Swift tests give the same derived values as the web tests
- [ ] Choosing a Theme recolours chrome and accent on Mac, iPad and iPhone, Light and Dark
- [ ] Preview cards behave as on web
- [ ] make screenshot checked for a light and a dark Theme on each device
