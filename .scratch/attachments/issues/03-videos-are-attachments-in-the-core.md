# 03: Videos are Attachments in the core

Spec: .scratch/attachments/spec.md
**ADRs:** ADR-0044, ADR-0029, ADR-0026, ADR-0035, ADR-0028

**What to build:** A Video in a Task or Note is kept and cleaned up like an Image. MP4 and MOV are told by their first bytes (`ftyp` brands) and kept byte for byte as `<id>.mp4` / `<id>.mov`; any other video is refused. `![](<id>.mp4)` parses as a Video block. Closing, Revert, Deleting, cancelling a New Task sheet and releasing treat Videos as Images. Notes no longer ignore Video files beside them. The stores can add an Attachment from a file path by copying it, never through bytes in memory. Sync carries Videos unmerged.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] MP4 and MOV detected by bytes; MKV, AVI, WebM and non-video bytes refused
- [ ] A Video file name counts as an Attachment's; a bad id or extension doesn't
- [ ] A Video reference parses as a Video block, inserted on a line of its own
- [ ] Tasks: an added Video is kept byte for byte; adding from a path copies the file; Close plus commit Deletes it; Revert keeps it; a Video another Task shows stays
- [ ] Notes: the same, and a Video beside a Note isn't ignored
- [ ] Sync transfers a Video unmerged (test against a directory storage)
- [ ] `penta tasks show --json` lists a Video's path (with 02)
- [ ] Small MP4 and MOV fixtures committed
