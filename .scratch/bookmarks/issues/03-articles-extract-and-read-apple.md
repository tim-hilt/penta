# 03: Articles: extract and read on Apple

Spec: .scratch/bookmarks/spec.md
**ADRs:** ADR-0028, Bookmarks ADR-0001, Bookmarks ADR-0002

**Status:** done

**Blocked by:** 02

**What to build:** Saving now keeps the page's Article. The core finds the main text with Readability-style scoring (text density, link density, class/id hints), decides whether the page reads like an article, and converts the text to ADR-0028's Markdown subset: headings below `###` become `###`, tables become one line per row. Menus, ads, comment sections, cookie banners and footers are left out. The Save sheet shows the app's decision as a toggle the user can flip. The Article is the `.md` body and is never edited. Rows mark Bookmarks that have an Article. Tapping such a row opens a Reader: read-only, the Article in the Markdown styling from `penta-base` with markers hidden throughout, following Appearance. Links in the Article open in the browser, and Open Page is in the Reader. Text only; images come in 04.

- [x] Extraction tests on fixtures: blog article, news page with ads and comments, docs page, a home page that is no article, broken markup, headings, tables, code blocks, nested lists, relative links
- [x] Store tests: Save with and without an Article; the toggle overriding the decision
- [x] Reader shows an Article on mac, ipad and iphone; `make screenshot SCREEN=article` added and checked in light and Dark mode
- [x] `make check` passes
