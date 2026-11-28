# 06: Delete a Tag (web)

Spec: .scratch/manage-tags/spec.md
**ADRs:** ADR-0023

**What to build:** Each row on the web Manage Tags subpage has a Delete button. After confirming "Delete 'work'? It is Removed from every Item." in a native dialog, the Tag is Removed from every Task, Open or Closed, and forgotten, as on Apple.

**Blocked by:** 03, 05

**Status:** done

- [x] The wasm bindings expose Delete a Tag
- [x] A Delete button on each row, confirmed by a `<dialog>`, where Cancel changes nothing
- [x] The subpage and open Tasks list reflect the Delete immediately
- [x] Model tests cover Delete; Cancel only closes the dialog (checked in a browser)
