# 03: Bare Web Links in Articles

Spec: .scratch/web-links/spec.md
**ADRs:** ADR-0028

**Status:** ready-for-agent

**Blocked by:** 02

**What to build:** A bare address written in an Article's text is a Web Link in the Reader, on Apple and on the web: underlined in the text colour, opening on the in-app page sheet on Apple and in a new tab on the web. Find still matches its text.

- [ ] Core: Article Text's link ranges include bare addresses, with the same rule as Descriptions; Markup and Reading Progress offsets unchanged. Tested in Article Text tests
- [ ] Apple and web Reader link and open them. Tested in the Reader tests
