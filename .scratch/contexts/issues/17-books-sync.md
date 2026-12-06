# 17: Books Sync

Spec: .scratch/contexts/spec.md
**ADRs:** ADR-0016, the folder ADR

**Blocked by:** 10, 13

**Status:** in-review

**What to build:** Books Sync through the one engine: Book Files are transferred but never merged; state files are merged by the Books merge hook: Highlights and Comments by their ids with each field's latest change winning and deletions kept, Reading Progress and Last Read together with the newest Last Read winning, Custom Colors united with a removal winning over concurrent use, the latest Default Highlight Color. A Delete wins. Both clients Sync the Books folder; the web bindings include the merge hook.

**Risky: extra testing.** Merges decide whether Markup survives.

1. Test that the merge hook is order-independent and idempotent: merging A with B equals B with A, and merging twice changes nothing, over generated Markup states.
2. Cover every rule from the description in two- and three-Device scenarios through the engine's multi-Device tests, including double imports while apart and a Delete racing a new Highlight.
3. Test that an unparseable state file is skipped, not overwritten.
4. Run the web Cloud Backing suite with Books files present.
5. Do a manual end-to-end check between the Mac app and the iOS simulator against the self-hosted server.

- [x] Book Files transfer between Devices unchanged
- [x] Merge rules for Highlights, Comments, Reading Progress and preferences, each tested
- [x] Order-independence and idempotence tests over generated states
- [x] Delete beats a concurrent Highlight
- [x] The web app Syncs the Books folder
- [ ] Manual end-to-end check noted in the ticket's comments

## Notes from the review of 11–15

- The details pass runs once per `read_missing_details` call (at launch). Books a Sync step brings in need the client to list again and start the pass again; today the Gallery also doesn't notice Files added in Finder while the app runs.
- `Folder::scan` matches states to Files by name first come: two states naming one file name (different SHA-256s, e.g. after a name clash) must be kept apart by Sync.
- `Folder::scan` hashes a File again when it is newer than its state file; a File written by Sync after its state costs one extra hash, then the state is rewritten with unchanged bytes.

## Comments

- Books is two Sync folders over the same cloud folder: `Books/` holds the Book Files (opaque: transferred, never merged; a one-sided change uploads or downloads, and two changed versions are both kept, the local one as "<name> 2") and `Books/.state/` holds the state files merged by `penta_books::sync` (`BookStates` in `penta-cloud`). A `Storage` is flat, so in the cloud both kinds sit at the root of `penta/Books`: state files end in `.json`, so they never meet a Book File. See ADR-0020.
- Merge metadata is in the state files, not in the public `Highlight`/`PageComment` records: `changes` records when a Highlight's color or Comment, or a page Comment's text, last changed and what was deleted; `Preferences` records when the Default Highlight Color was set and which Custom Colors were removed. Absent times decode as 0, so old state files still load; files are rewritten with the new keys only once they change.
- A deletion is a tombstone (Highlight, page Comment, Custom Color), so a Highlight made on another Device never brings back one that was removed; a Book's Delete removes its File and state, and both Sync folders then delete them elsewhere even if a Highlight was added meanwhile.
- An unparseable state file is not uploaded and not downloaded over a good one: `Merge::transfers_unparseable` is false for `BookStates` only, so Drawings written by other tools still travel.
- Tests: `penta-books` (state/preferences/sync unit tests, including generated order-independence and idempotence over 200 Markup pairs); `penta-cloud` integration tests for Book transfers, name clashes, Highlight/Comment merges, Reading Progress, Custom Colors and Default Highlight Color, double Imports while apart, Delete against a concurrent Highlight, and an unparseable state file; web `CloudBackingBooks.test.ts` against the real wasm (transfer, state merge, unparseable).
- Checks run: `make check` (web formatting, lint, typecheck, the web suite against the real wasm, Rust formatting, clippy and all tests), `make core-apple`, and the Apple app builds for macOS and the iOS Simulator.
- Also covered: a Book File changed after a Sync reaches the other Devices, two differently changed Files under one name are both kept (`Book 2.pdf`), and two states that named one File after a name clash stay two Books with their own Markup (only the lower Item ID follows the File's changes; the other finds its renamed File by SHA-256).
- Not done by hand: the end-to-end Sync between the Mac app and the iOS simulator against the self-hosted server. Covered by the multi-Device directory-storage tests, the WebDAV tests with rclone, and the web Cloud Backing suite; still to do by a human.
