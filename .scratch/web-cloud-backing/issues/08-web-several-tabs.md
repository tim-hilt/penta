# 08: Web: several tabs

Spec: .scratch/web-cloud-backing/spec.md
**ADRs:** ADR-0016

**Blocked by:** 07

**Status:** done

**What to build:** With the web app open in several tabs of one browser, only one tab runs a Sync step at a time, and every tab shows the same Drawings: a tab whose step changed Drawings tells the others, which relist their Gallery and merge into their open Drawing. Connecting or Disconnecting in one tab starts or stops Sync in the others.

- [x] Steps run only while holding a Web Lock for Sync
- [x] A BroadcastChannel carries changed names, Connect and Disconnect to the other tabs
- [x] Vitest: steps of two modules on one storage never overlap; a change Synced by one module reaches the other's Gallery and open Drawing; Disconnect in one stops the other
