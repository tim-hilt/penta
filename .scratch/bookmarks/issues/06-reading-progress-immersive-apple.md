# 06: Reading Progress, Last Read and Immersive Mode on Apple

Spec: .scratch/bookmarks/spec.md
**ADRs:** Bookmarks ADR-0002, Books ADR-0004, Books ADR-0006

**Status:** done

**Blocked by:** 03

**What to build:** The Reader keeps Reading Progress as a UTF-16 offset into the Article's stored Markdown and reopens there. Progress moves back if the user scrolls back and leaves there, as in Books. Last Read is kept. Rows and Bookmark Details show Reading Progress as a percentage. The Reader gets Immersive Mode, hiding everything but the Article. Progress and Last Read live in the Bookmark's state file (Bookmarks ADR-0002). Drop Article and Delete take them.

- [x] Store tests: Reading Progress and Last Read round-trip; percentage from offset over length; no state file for a Bookmark never read; Drop Article and Delete remove the state file
- [x] Reopening an Article lands where it was left
- [x] `make check` passes
