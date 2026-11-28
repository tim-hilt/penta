# 03: Cloud storage handles nested paths

Spec: .scratch/notes/spec.md
**ADRs:** ADR-0012, ADR-0020, ADR-0031

**Status:** done

**Blocked by:** None (can start immediately)

**What to build:** The storage interface takes `/`-separated paths relative to its Context folder, lists recursively and creates and lists empty directories. The directory storage, iCloud Drive, WebDAV (Depth 1 per directory), Google Drive and OneDrive implement it, as does the web storage the Sync runner uses. Flat Contexts (Drawings, Tasks, Books) see no change.

- [x] The shared storage contract tests cover nested put, get, delete, recursive listing and empty directories, and run against the directory storage and every provider's fake
- [x] Path segments starting with `.`, empty, `.` or `..` are still refused
- [x] Drawings, Tasks and Books Sync tests pass unchanged
- [x] `make check` passes
