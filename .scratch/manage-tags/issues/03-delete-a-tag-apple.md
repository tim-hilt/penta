# 03: Delete a Tag (Apple)

Spec: .scratch/manage-tags/spec.md
**ADRs:** ADR-0021, ADR-0022, ADR-0023

**What to build:** On the Manage Tags page, swiping a Tag left (iPhone, iPad) or opening its context menu (Mac) offers a red Delete. After confirming "Delete 'work'? It is Removed from every Item.", the Tag is Removed from every Task, Open or Closed, and its Tag Color is forgotten. Cancel leaves everything as it was, and the History is untouched.

**Blocked by:** 01

**Status:** done

- [x] The Tasks store Removes a Tag everywhere: every Task file carrying it, Open or Closed, is saved without it and with a new `updated`. The History is unchanged (tested).
- [x] Delete a Tag in the bindings first Removes the Tag from every Context's Items (today only Tasks), then forgets it in the Tags. Repeating it after an interruption finishes the job (tested).
- [x] Trailing swipe action on iOS and context menu on the Mac, both confirmed by a confirmation dialog
- [x] The open Tasks list and the Manage Tags page reflect the Delete immediately
- [x] A Tag with the same name typed later starts grey
- [x] Model tests cover Delete and Cancel
