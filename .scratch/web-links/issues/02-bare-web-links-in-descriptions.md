# 02: Bare Web Links in Descriptions and Note Bodies

Spec: .scratch/web-links/spec.md
**ADRs:** ADR-0028

**Status:** ready-for-agent

**Blocked by:** 01

**What to build:** A bare `http://`/`https://` address in a Description or Note Body is a Web Link: underlined and clickable once rendered, plain and not clickable on the caret's line, on Apple and on the web. The core finds them and reports them among the Description's links (no markers, target = the address), so clients style and open them as they do `[text](url)`.

- [ ] Core (TDD): `http`/`https`, case-insensitive; not after a word character or `/`; runs to whitespace or `<`; trailing `.,;:!?'"` trimmed repeatedly; trailing `)` trimmed only while `)` outnumber `(`
- [ ] Core: not `www.`, `mailto:`, `<…>`; not in code spans, code fences, Image/Video lines, or inside a `[text](target)`; UTF-16 offsets around emoji
- [ ] Row preview of a Description keeps a bare address as plain text
- [ ] Apple and web: bare link rendered like a Markdown link, raw on the caret line. Tested in the styler and Description field tests
