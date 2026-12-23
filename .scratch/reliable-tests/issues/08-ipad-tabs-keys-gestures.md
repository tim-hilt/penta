# 08: Gallery, Tag chip and gesture tests know the iPad

Spec: .scratch/reliable-tests/spec.md
**ADRs:** ADR-0039

**What to build:** Tests that fail on the iPad only because they expect an iPhone pass there, or are skipped with a reason. The app itself is right in all of them.

**Blocked by:** 07

**Status:** in-review

- [x] The gesture harness suite is disabled on an iPad: its app-owned tabs are the iPhone's.
- [x] One shared helper opens a tab in the iPhone's tab bar, the iPad's top tabs and the Mac's sidebar. All seven `GalleryFlowUITests` that failed pass on the iPad.
- [x] One shared helper types `@` on both keyboards; the iPad's has two "more" keys. The three Tag chip tests pass on the iPad.
- [x] The changed tests still pass on the iPhone.
- [x] `make check` passes.
