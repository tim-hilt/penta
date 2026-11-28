# 06: Web: merges, first Connect and deletes

Spec: .scratch/web-cloud-backing/spec.md
**ADRs:** ADR-0011, ADR-0016

**Blocked by:** 05

**Status:** done

**What to build:** The web app is a full Device in every case the native app handles: concurrent edits of one Drawing in the browser and elsewhere merge Element by Element; Connecting a browser that already has Drawings merges same-named ones that share Elements (or are both empty) and keeps unrelated ones with the browser's renamed ("Sketch 2"); an edit wins over a delete; a write lost to another Device's overwrite heals on the next Sync; Connecting again after a Disconnect duplicates nothing. The rules are the shared step machine's; this ticket proves them through the web app and fixes what the web runner gets wrong.

- [x] Vitest with two or three Devices over the in-memory WebDAV server for each case above, including erases, images (`files`), and `appState` kept
- [x] An unreadable Drawing is left alone on both sides
