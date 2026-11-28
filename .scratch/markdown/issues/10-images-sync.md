# 10: Images Sync across Devices

Spec: .scratch/markdown/spec.md
**ADRs:** ADR-0020, ADR-0029

**Status:** done

**Blocked by:** 07

**What to build:** With Cloud Backing, an Image pasted on one Device shows on every other one. Image files are transferred without merging, as Book Files are, while Task files still merge three-way.

- [x] The Tasks merge hook treats Image files as items that are transferred and never merged (tested beside the existing merge hook tests)
- [x] Sync test: an Image added on one side arrives on the other, and an Image Deleted on one side is Deleted on the other
- [x] `make check` passes
