# 04: Length of lines and arrows

Spec: .scratch/dimensions/spec.md
**ADRs:** ADR-0006, ADR-0008

**Blocked by:** 01

**Status:** done

**What to build:** A line or arrow shows its length while it is drawn, resized by its box, or changed by dragging a Point handle (moving a point or adding one from a middle handle). The length runs along the clean path (not the sketched stroke): along the curve for rounded lines, segment by segment for elbow arrows, and including the closing segment of a closed polyline. It shows as one plain label at the middle of the path length, offset a fixed screen distance to one side, with no dimension line or ticks.

- [x] Core: drawing, box-resizing and Point-handle dragging of a line or arrow give one length label, with the setting on (a lone line has no transform box, so only drawing and Point handles apply)
- [x] Core: the length of a straight polyline, a rounded (curved) line, an elbow arrow and a closed polyline matches its path, tested against hand-computed values (an elbow arrow is reached by no gesture yet, so its path is tested directly)
- [x] Core: the label sits at the middle of the path length, offset a constant screen distance at any zoom
- [x] Core: a Selection of several Elements that includes lines still gets the box pair from ticket 03 when that ticket has landed (no length per line)
- [x] Rust tests through the Editor's public API
- [x] Checked by eye on one device (web, with Playwright)
