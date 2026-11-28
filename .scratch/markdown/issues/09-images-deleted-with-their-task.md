# 09: Images are Deleted with their Task, or once nothing shows them

Spec: .scratch/markdown/spec.md
**ADRs:** ADR-0026, ADR-0029

**Status:** done

**Blocked by:** 07, 08

**What to build:** Closing a Task (once Revert is gone) or Deleting it Deletes its Images, and Revert keeps them. An Image whose reference was removed in a sheet is Deleted when the sheet closes, unless another Task's Description still shows it. Undo inside the sheet still brings it back. Images pasted into a New Task sheet are Deleted on Cancel, and on Add if they were removed again. There is never a sweep of every unreferenced Image. This works on Apple and web.

- [x] Store: releasing Images (tested with referenced, unreferenced and shared between two Tasks, and with an Image that has no referencing Task surviving every operation except release)
- [x] Store: Close and Delete release, and Revert keeps (tested)
- [x] Both bindings expose release
- [x] Apple and web sheets release the references they started with or added: the edit sheet on close, the New Task sheet on Cancel and Add (model tests)
- [x] `make check` passes
