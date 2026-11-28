# 14: Web: links and Sync

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0016, ADR-0018, ADR-0020

**What to build:** `/tasks` and `/tasks/<id>` work in the address bar, in new tabs and offline, and an unknown id lands on the Active list. With WebDAV Cloud Backing Connected, the web app Syncs Tasks and their History like the native apps.

**Blocked by:** 09, 13

**Status:** done

- [x] `/tasks` and `/tasks/<id>` routes, with back and forward, and the server fallbacks of ADR-0018
- [x] An unknown id lands on the Active list
- [x] The web Sync loop covers the `Tasks` and `.history` folders
