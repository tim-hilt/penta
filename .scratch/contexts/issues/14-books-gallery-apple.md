# 14: Books Gallery on Apple

Spec: .scratch/contexts/spec.md
**ADRs:** Books ADRs

**Blocked by:** 04, 13

**Status:** done

**What to build:** The Books tab shows the Books Gallery from the former Leaf client: Covers, sort by Date Imported or Title, Library Search, Import ("+", the File menu and drop), Delete after confirming, Reading Progress on Covers. The Swift code sits in the Books folder of the client, on `penta-bindings`, using the app's Appearance. Its own Cloud Backing UI is removed. Opening a Book shows a temporary stub until the Reader arrives.

- [x] The Books tab lists Books with Covers; sort and Library Search work
- [x] Import by "+", menu and drop; importing a present File shows the existing Book
- [x] Delete after confirming removes File and state
- [x] The client's Gallery and library tests moved and passing; no Leaf naming left in the Swift code
- [x] Screenshots for iPhone, iPad and Mac checked by eye

Notes: screenshots checked for iPhone and iPad (`make screenshot DEVICE=… SCREEN=books`); the Mac one can't be taken here (window capture fails, also for the Canvas), so that part of the last bullet is open.

Review: the Mac screenshot (`make screenshot DEVICE=mac SCREEN=books`) worked at review and looks right. Recently Read sorting, dropped here, is back (spec story 60: everything Leaf did); Covers are now saved per File content (SHA-256), so a File edited outside the app gets a new Cover.
