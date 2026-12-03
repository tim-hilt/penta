# 01: One list of Sync folders, used by the Apple apps

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** ADR-0016, ADR-0020, ADR-0023, ADR-0034

**What to build:** Point 1, native half; `.scratch/sync-folder-list/spec.md` is authoritative. The cloud crate owns one ordered list of Sync folders, each with its cloud folder, local path, Sync state name, merge hook and the Contexts it tells. The native bindings start and Reconnect Cloud Backing by looping over it, from one local root and one state root. The foreign Sync observer's per-Context callbacks become one `changed(context, names)`. In the Apple apps, a Highlight Colors change from another Device now reaches Bookmarks as well as Books.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Cloud crate test (test first): every Sync folder known today is listed in today's order; state names are unique except where folders share a cloud folder on purpose; every cloud folder is in the Connect check
- [ ] Today's state folder names are kept, so the first Sync after the change neither downloads nor uploads everything
- [ ] New Apple test: a changed Highlight Colors file tells both Books and Bookmarks
- [ ] `CloudBackingTests` pass unchanged; the rclone Sync tests pass
- [ ] `make check` passes
