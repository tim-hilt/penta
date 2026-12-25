# Leaving a Drawing whose save fails drops its edits

Status: needs-triage
Spec: ../spec.md
**ADRs:** none

`OpenDrawing.saveScene` keeps the changes for the next save if a write fails (storage full), but `Gallery.close` and `Gallery.show` free the editor after it all the same: going back or opening another Drawing loses the edits without a word. Seen with `FullStorage`: draw a rectangle, let writes fail, open another Drawing, open the first again; the rectangle is gone.

To decide: stay on the Canvas and say why (it can't show a failure yet), or leave and keep the unsaved bytes for a later write, as `UnsavedFiles` does for Tasks, Notes and Bookmarks.
