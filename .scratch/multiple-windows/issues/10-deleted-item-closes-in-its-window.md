# 10: A Deleted Item closes in its Window

Spec: .scratch/multiple-windows/spec.md
**ADRs:** ADR-0046

**What to build:** When an Item is Deleted while it is open in a Window, that Window closes it and shows its Context's list. This applies whether it was Deleted in another Window, by the CLI or by a Sync. The open-Items record frees it.

**Blocked by:** 08

**Status:** in-review

- [x] Unit test: Deleting an Item through Window state A closes it in Window state B, which shows the list.
- [x] Unit test: the open-Items record no longer holds the Deleted Item.
- [x] The rule holds for each Context's Items.
- [x] `make check` passes.
