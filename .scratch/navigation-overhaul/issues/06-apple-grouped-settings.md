# 06: Grouped Settings (Apple)

Spec: .scratch/navigation-overhaul/spec.md
**ADRs:** none

**What to build:** The Settings root is grouped. Common: Appearance as an inline picker, a Tags row opening Manage Tags, and a Cloud Backing row showing the Connected Cloud Provider and the Sync status and opening the Cloud Backing form. Contexts: one row per Context with settings of its own, today only Books (Page Style, Page Colors, Highlight Colors). Contexts without settings are left out. The same view serves the Mac's Settings window.

**Blocked by:** 05

**Status:** done

- [x] Every setting works as before, only regrouped
- [x] The Cloud Backing row shows the Cloud Provider and status, or that none is Connected
- [x] Notes, Drawings, Bookmarks and Tasks have no Contexts row
- [x] `make screenshot SCREEN=settings` checked on iphone; the mac capture fails here ("could not create image from window", no screen-capture access)
