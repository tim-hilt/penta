# 05: Apple: Attach button for Images

Spec: .scratch/attachments/spec.md
**ADRs:** ADR-0029, ADR-0044

**What to build:** The user attaches photos from their library. An Attach button in a Task's Description editor (the New Task sheet included) and in a Note's Body opens the system `PhotosPicker` for images, with several at once and no Photos permission. Picked Images go in at the cursor, each on a line of its own, in the order picked; without a cursor, at the end. On iPhone, iPad and Mac.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Attach shows on iPhone, iPad and Mac in the Description editor, the New Task sheet and a Note's Body
- [ ] Several picked Images go in in picking order, each on its own line, at the cursor or else the end
- [ ] No Photos permission prompt appears
- [ ] Images of a cancelled New Task sheet are Deleted
- [ ] Placement covered in the insert tests; one UI test that Attach shows the picker
