# Stores set Tags and Blocked by exactly, in one write

Status: ready-for-agent
**ADRs:** ADR-0001, ADR-0014, ADR-0021, ADR-0023, ADR-0036

## Problem Statement

The Tasks, Notes and Bookmarks stores can only add or remove one Tag at a time. The Tasks store can likewise only add or remove one Blocker at a time, and its `edit` can add Tags but never remove them. So every client model works out the difference itself. The Swift and TS Tasks models compare saved and wanted Tags and Blockers, keep the saved Title when the typed one is empty, and merge Quick Add's Tags. The Swift and TS Notes and Bookmarks models each have their own `setTags` loop. That's six copies of the same rule in two languages.

The user notices this in three ways:

- **One edit becomes several writes.** Saving a Task's sheet that drops two Tags writes the file three times. Each write bumps `updated` and wakes Sync.
- **An edit can be half-applied.** If a Note's Tags change fails partway (for example, an invalid Tag), the Tags already changed are kept. The web Notes model even documents this.
- **The copies differ.** The web Tasks model trims the Title and skips the write when nothing differs. The Apple model does neither, so the same edit can save a different Title on iPhone than in the browser.

## Solution

Each store gets an operation that sets a property to exactly the value given, in one write:

- Tasks: the Title, Description, Priority and Tags of a Task, plus its Blocked by
- Notes and Bookmarks: their Tags

The rules (trimming, "an empty Title keeps the saved one", leaving unchanged values alone, which new Tags join the Tags file) live once in the core, tested there. The client models pass on what the user chose and reload.

## User Stories

1. As a user, I want saving a Task's sheet to write its file once, so that Sync uploads one change, not several.
2. As a user, I want removing Tags from a Task to happen in the same write as the rest of the edit, so that another Device never sees a half-saved Task.
3. As a user, I want a Task edit with an invalid Tag to save nothing, so that I never get part of what I typed.
4. As a user, I want a Task's Title trimmed the same way on every Device, so that the same edit gives the same Title everywhere.
5. As a user, I want clearing a Task's Title to keep its saved Title and save the rest, on every Device, as both apps do today.
6. As a user, I want saving a Task I didn't change to write nothing, so that Sync stays quiet.
7. As a user, I want Tags I put on a Task to keep the order I gave and Tags it kept to stay where they were, so that the order doesn't jump.
8. As a user, I want Tags that are new to me to join the Tags file and count towards Relevance, exactly as adding them one by one does today.
9. As a user, I want a Tag I removed from a Task to stay known, as today, so that it is still suggested.
10. As a user, I want setting a Task's Blocked by to exactly the Tasks I picked to happen in one write, so that its Blockers never show half-changed.
11. As a user, I want setting Blocked by to refuse the whole change if one Blocker is not allowed (itself, its Parent, its Subtask, a loop), so that nothing is saved halfway.
12. As a user, I want Blocked by entries pointing at Tasks that no longer exist dropped as today, so that a set never fails because of them.
13. As a user, I want changing a Task's Priority from its row to leave its Title, Description and Tags as saved, so that a quick change never overwrites the sheet.
14. As a user, I want toggling one Tag from a row to change only that Tag, so that quick edits stay quick and safe.
15. As a user, I want Quick Add's Tags committed to a Task being edited to be added, never to remove ones it has, as today.
16. As a user, I want setting a Note's Tags to write the Note once, so that Sync uploads one change.
17. As a user, I want setting a Note's Tags with an invalid Tag to save nothing, so that the Note isn't left half-tagged.
18. As a user, I want setting a Bookmark's Tags to write the Bookmark once, with the same rules as Notes.
19. As a user, I want Notes and Bookmarks to treat new and removed Tags exactly as Tasks do, so that Tags behave the same in every Context.
20. As a developer, I want the client models to stop comparing saved and wanted values, so that a rule change is made once, in Rust.
21. As a developer, I want one store operation per "set exactly" need, so that the bindings expose fewer, deeper calls.
22. As a developer, I want the per-Tag and per-Blocker operations kept only where a single-item action needs them (row toggles, Delete a Tag), so that the stores' interfaces don't grow overall.

## Implementation Decisions

- **Tasks store:** `edit` becomes "set exactly":
  - It takes the Title, Description, Priority and the full list of Tags. Tags not in the list are removed, so the add-only behaviour is gone.
  - An empty Title (after trimming) keeps the saved Title instead of failing with `EmptyTitle`; the rest is still saved. `create` still refuses an empty Title.
  - An invalid Tag fails with `InvalidTag` before anything is saved.
  - Existing guarantees stay: Priority is clamped, unknown properties are kept, no write when nothing changed, and invalid Tags written by other tools are not stripped when the Tags are unchanged.
- **Tasks store:** a new "set Blocked by" operation takes the full list of Blockers. It checks every addition with today's refusal rules before writing, then writes once. Adding or removing a single Blocker is no longer needed by the clients and goes from the bindings. The store keeps whatever its own tests and other operations use.
- **Notes and Bookmarks stores:** each gets "set Tags" with the same rules:
  - kept Tags stay in place and new ones are appended in the given order
  - one write, or none if nothing changed
  - all or nothing on an invalid Tag
  - new Tags put on the Tags file as single adds do today (Relevance per ADR-0036), and removed ones stay known
- **Shared rule:** the Tag-list rule (keep order, append new, validate all, report which were added) is the same for all three Contexts. It lives once in the shared base crate (ADR-0017), next to the Tags file it feeds.
- **Bindings:** both bindings expose the new operations with the same names and shapes (ADR-0014). The single add/remove Tag stays for the row toggle and Delete a Tag. Per-Blocker add/remove goes from both bindings.
- **Client models (Swift and TS, Tasks, Notes, Bookmarks):**
  - `edit`, `setBlockedBy` and `setTags` pass the user's values straight through and reload.
  - `setPriority`, `toggleTag` and Quick Add commit stay in the clients, because they are UI decisions about which saved values to keep. They call the new `edit` with the saved values filled in.
  - The "is leaving blocked" UI state that depends on an empty Title stays in the clients.

## Testing Decisions

- Test external behaviour through the store, the highest seam: what the file holds afterwards, how many writes happened, what the Tags file holds. Prior art:
  - the Tasks store's inline tests (for example, the existing "writes nothing when nothing differs" and Blocker-refusal tests)
  - the Notes and Bookmarks store tests
- **Write the store tests first (red, green):**
  - set Tags removes, adds and keeps order
  - one write
  - no write when unchanged
  - invalid Tag saves nothing
  - empty Title keeps the saved one
  - set Blocked by refuses all on one bad Blocker
  - Relevance counted only for added Tags
- **Client model tests** (`TasksModelTests`, `NotesModelTests`, `BookmarksModelTests`, `TasksModel.test.ts`, `NotesModel.test.ts`, `BookmarksModel.test.ts`) keep passing. Delete any that only checked the client-side comparing. Add one per platform for the case that used to differ: a Title with surrounding spaces is saved trimmed.
- **Web Cloud Backing:** `CloudBackingTasks.test.ts` gets one test that saving a sheet that removes Tags uploads the Task once.

## Out of Scope

- Making Notes' `edit` (Title and Body) take Tags too. Notes save Title and Body as you type and Tags separately, and that stays.
- Changing how Delete a Tag works (`remove_tag_everywhere`).
- Changing the History log (ADR-0022) or Revert behaviour.
- Any UI change.

## Further Notes

- Found by `cq`: `TasksModel.swift` ↔ the Tasks bindings ↔ the Tasks store change together about 70% of the time, and both `TasksModel` files rank among the top hotspots.
- The web Tasks model's own "nothing differs" check becomes redundant once `edit` sets Tags in one write. The store already writes nothing when nothing changed.
