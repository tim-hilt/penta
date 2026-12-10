# 01: Prefactor: Images become Attachments in name

Spec: .scratch/attachments/spec.md
**ADRs:** ADR-0029, ADR-0044

**What to build:** Rename the Image code to the glossary's Attachment, with no change in behaviour. The core's format module, the Markdown targets and insertion, and the Tasks and Notes stores' add, read and release take Attachment names (`attachment_targets`, `add_attachment`, `read_attachment`, `release_attachments`). The UniFFI and wasm bindings, the Swift Image source and the web `DescriptionImages` follow. Image stays the name of the picture kind of Attachment.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] No Image-named API is left for what is now an Attachment in the core, bindings, Swift or web code; an Image-specific helper keeps its name
- [ ] Doc comments use Attachment, Image and Video as the Tasks and Notes glossaries define them
- [ ] No test changes beyond renames; `make check` passes
