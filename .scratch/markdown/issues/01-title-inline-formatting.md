# 01: Title Inline formatting, tracer bullet through core, Apple and web

Spec: .scratch/markdown/spec.md
**ADRs:** ADR-0001, ADR-0014, ADR-0028

**Status:** done

**Blocked by:** None (can start immediately)

**What to build:** The Markdown module in `penta-base` with **parse a Title** (Inline formatting only), exposed in both bindings. Task rows, Subtask rows, the Parent line and Blocker names render the Title formatted on Apple and web. The Title field (Quick Add) shows Inline formatting while unfocused and raw markers while focused. Quick Add never treats text inside a Code span as a Shortcut.

- [x] `penta-base` Markdown: parse a Title into emphasis, strong and code spans with marker ranges, in UTF-16. Tested: each kind, nesting `***x***`, unmatched markers (`2 * 3`), block syntax staying literal, emoji ranges
- [x] Quick Add: Shortcuts inside Code stay text, a Shortcut inside emphasis counts, the reported Title keeps its markers (tested)
- [x] UniFFI and wasm bindings expose parse a Title
- [x] Apple rows and the Title field render it; checked with `make screenshot` in light and Dark mode
- [x] Web rows and the Title field render it
- [x] `make check` passes
