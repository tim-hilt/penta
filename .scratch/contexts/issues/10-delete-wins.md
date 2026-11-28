# 10: A Delete wins

Spec: .scratch/contexts/spec.md
**ADRs:** ADR-0011, ADR-0016

**Blocked by:** 09

**Status:** done

**What to build:** A Delete wins over edits made elsewhere at the same time, in every Context: a Device that finds a file missing in the cloud that it had at its last Sync deletes its local copy, even if it changed it since. A file that was never Synced is uploaded, not deleted. This replaces "an edit wins over a delete".

**Risky: extra testing.** Getting this wrong deletes user data.

1. Rewrite each test that asserts the old rule to assert the new one, and list them in the ticket's comments.
2. Cover the whole matrix across two and three Devices: delete vs edit, delete vs rename, delete vs delete, delete while Disconnected then Connect, delete during a Sync interrupted midway, and a file created independently on another Device with the same name as a deleted one.
3. Add a test that a Device's never-Synced files are never deleted, including right after first Connect and after Disconnect plus Connect.
4. Cover the open Drawing on both clients: one deleted elsewhere closes, with no autosave bringing it back.
5. Run the web Cloud Backing suite.

- [x] Delete beats concurrent edits and renames on every Device
- [x] Never-Synced files are uploaded, never deleted, including around Connect and Disconnect
- [x] An open Drawing deleted elsewhere is closed and not written back by autosave, on both clients
- [x] The scenario matrix and the rewritten tests pass
- [x] ADR-0011 and the folder ADR say a Delete wins


## Comments

- The rule is in `decide` (`crates/cloud/src/step.rs`): a file missing on one side with a Synced base is deleted on the other, edited or not. A failed guarded local delete (app wrote meanwhile) no longer forgets the base, so the next step deletes it.
- Rewritten tests: `a_delete_wins_over_an_edit_either_way_round` (was `an_edit_wins_over_a_delete`), `a_drawing_deleted_on_one_side_and_changed_on_the_other_is_deleted_everywhere`, `a_rename_crossing_an_edit_leaves_only_the_renamed_drawing_everywhere`, web `a delete wins over an edit, either way round`, web `OpenDrawing` "is deleted when Sync deletes it…", Swift `aDeletedFileWinsOverUnsavedEditsAndNothingBringsItBack` (replacing the keep-open test); `switching_cloud_provider_merges_without_duplicates` now forgets the Device's state first, as a real provider switch does.
- New matrix tests (`sync.rs`): rename×rename, delete×delete, three Devices, offline delete then Connect, step interrupted midway, same name created independently, never-Synced files around Connect/Disconnect. A Drawing deleted while Disconnected still comes back (no history), per ADR-0011.
- Open Drawing: Apple no longer has `keepsDeletedDrawingOpen`/`isCloudBacked`; web has `onDeleted`, Gallery closes it. Review: a rename by another Device no longer closes a Drawing open on Apple: a step deletes local files last, and `OpenDrawing` follows a vanished file to the one holding its Item ID.
- Ran `make check`, `make test` (Mac) and `make web-test` (real wasm).
