# 08: Apple: showing, ending and losing the tie

Spec: .scratch/disk-files/spec.md
**ADRs:** ADR-0040

**What to build:** The user sees which Drawings have a Disk File and can end the tie, and the app copes when the file is gone or the grant is lost.

**Blocked by:** 06

**Status:** ready-for-agent

- [ ] Gallery cards of Drawings with a Disk File on this Device show a small badge
- [ ] The open Drawing's main menu shows "Saved to <file name>" and Stop Saving to File; the Mac window's subtitle shows the file name
- [ ] Stop Saving to File ends the tie and keeps both the Drawing and the file
- [ ] A Disk File deleted or moved, or a bookmark that no longer resolves, ends the tie, keeps the Drawing, and shows a short notice
- [ ] Deleting the Drawing, here or by Sync, leaves the Disk File untouched and drops the tie
