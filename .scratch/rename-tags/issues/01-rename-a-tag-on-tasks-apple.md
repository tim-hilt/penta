# 01: Rename a Tag on Tasks (Apple)

Spec: ../spec.md
**ADRs:** ADR-0023, ADR-0036, ADR-0045

**Status:** ready-for-agent

**Blocked by:** None (can start immediately)

**What to build:** In Manage Tags on Apple, a Tag offers **Rename…**:
- in the dialog that opens when you tap it (iOS)
- in its context menu (Mac)

Rename… opens an alert with a text field filled with the Tag's name. Characters a Tag can't contain are refused as you type, and the confirm button is disabled while the name is empty, invalid or unchanged. Confirming moves the Tag to the new name on every Task, where the old name was. The Tag keeps its Tag Color and Relevance, and the Rename doesn't raise its Relevance.

This ticket adds one core Rename call in the UniFFI bindings. It renames the Tag in the Tags file first, then on the Tasks, so that an interrupted Rename can be repeated without losing the Tag Color.

- [ ] `Tags` renames a Tag, carrying its Tag Color and Relevance. An unknown old name, an invalid new name or an unchanged name changes nothing.
- [ ] An Item's Tags get the new name in place of the old one, by a shared helper beside `set_exactly`.
- [ ] Every Task carrying the Tag gets the new name and a new `updated`; no other Task is written.
- [ ] Renaming neither raises Relevance nor adds the old name back.
- [ ] The UniFFI binding offers one `rename_tag` call and refuses invalid input with its existing invalid-input error.
- [ ] `TasksModel` renames and reloads, with a test in `TasksModelTests`.
- [ ] A Sync test shows a Rename on one Device reaching another.
- [ ] Layout checked by eye with `make screenshot`; `make check` passes.
