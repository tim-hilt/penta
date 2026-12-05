# 05: Web: showing, ending and losing the tie

Spec: .scratch/disk-files/spec.md
**ADRs:** ADR-0040

**What to build:** The user sees which Drawings have a Disk File and can end the tie, and the app copes when the browser's permission lapses or the file is gone.

**Blocked by:** 03

**Status:** in-review

- [x] Gallery cards of Drawings with a Disk File on this Device show a small badge
- [x] The open Drawing's main menu shows "Saved to <file name>" and Stop Saving to File
- [x] Stop Saving to File ends the tie and keeps both the Drawing and the file
- [x] A lapsed permission never blocks editing; "Allow saving to <file name>" asks again, and the pending changes are written once allowed
- [x] A Disk File deleted or moved on disk ends the tie, keeps the Drawing, and shows a short notice
- [x] Deleting the Drawing, here or by Sync, leaves the Disk File untouched and drops the tie
- [x] Clearing the tie drops its Device state (handle and last-exchanged bytes)
