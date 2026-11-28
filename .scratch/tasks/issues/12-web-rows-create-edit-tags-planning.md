# 12: Web: rows, create, edit, Tags, planning

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0014, ADR-0015, ADR-0021, ADR-0022

**What to build:** The web app's Tasks Context replaces its placeholder with the same Todoist-style rows as the Apple app: Priority-coloured circle, Title, faded truncated Description, fainter Tags. The user creates Tasks (Active by default), edits Title, Description, Priority and Tags with suggestions, and uses the context menu (right click or long press) to make Tasks Active or move them to the Backlog. Tasks and History live in the Origin Private File System.

**Blocked by:** 03, 04

**Status:** done

- [x] The wasm bindings expose the Tasks store; the `Tasks` folder lives in OPFS
- [x] Rows, the Active/Backlog switch, creating, the edit view and Tag suggestions work as on Apple
- [x] The context menu opens on right click and long press
- [x] Vitest suites cover the view models; the layout is checked in light and Dark mode
