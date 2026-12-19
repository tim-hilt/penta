# 01: Per-Window state and menu commands on the focused Window

Spec: .scratch/multiple-windows/spec.md
**ADRs:** ADR-0046

**What to build:** Each Window creates its own Window state in its root view, starting with what `AppNavigation` holds today: the selected Context, the Settings sheet, the Command Menu and the confirmation. The app no longer creates it once for all Windows. The Go, Filter, Reader, Canvas, Import, Drawing File, Appearance and Format menus take their targets from the focused Window (focused scene values), not from app-wide models. The app still has one window, and nothing the user sees changes.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The Window state is created per Window and passed into its view tree; no app-wide navigation object remains.
- [ ] Every menu command acts on the focused Window's state; a command with no target in the focused Window is disabled.
- [ ] Remembering the last Context still works: any Context switch writes it, and a launch reads it.
- [ ] `penta://` links, the Command Menu and UI-test launch arguments behave as before.
- [ ] `AppNavigationTests` and the existing UI tests pass; `make check` passes.
