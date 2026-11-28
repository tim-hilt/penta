# 05: Group by follows the Tags (core and Apple)

Spec: .scratch/group-by/spec.md
**ADRs:** ADR-0023, ADR-0027

**What to build:** User stories 4, 35 and 36 on Apple. The Group-by field suggests existing Tags while the user types `@…`, leaving out the Tags already in the field, using the same suggestions as Quick Add.

- **Delete a Tag:** the Tag is also taken out of every Filter's Group by, together with its places. The same step that is safe to repeat and removes the Tag from every Task does this.
- **Concurrent Delete:** a Group-by Tag that is missing from the Tags file is added back, grey, when the Filters are read, as a Task's Tags are (ADR-0023).

**Blocked by:** 03

**Status:** done

- [x] Delete a Tag removes it from every Group by, and its heading disappears
- [x] Cross-Device sync test: a Tag Deleted on one Device while another adds it to a Group by comes back grey
- [x] Suggestions appear in the Group-by field and leave out Tags already listed
