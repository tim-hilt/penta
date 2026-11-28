# 02: Tracer: create a Filter and see its Tasks (Apple)

Spec: .scratch/filters/spec.md
**ADRs:** ADR-0019, ADR-0021, ADR-0024

**What to build:** A Filters entry at the end of the Tasks bar (after Active and Backlog) opens the Filters list. The user creates a Filter with a Title and a Query such as `@work & !@in-review`. A Query with a syntax error shows the error inline and can't be saved, and an empty Title can't be saved either. Opening a Filter shows the Active Tasks its Query matches (never the Backlog), Blocked Tasks and Subtasks included, each matched on its own Tags, in Active's order. Rows offer the same actions as in Active (Close, Revert, sheet, Move to Backlog), and the "+" opens the plain Quick Add adding to Active. A Task leaves the Filter as soon as it no longer matches.

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [x] Query module in the Tasks crate, tested in its source file: `@tag`, `!`, `&`, `|` and parentheses, with `!` binding tightest, then `&`, then `|`; optional whitespace; exact Tag match (`work` doesn't match `work/acme`); errors with position and message for a dangling operator, an unclosed parenthesis or an invalid Tag
- [x] Filters are stored as `Filters/<id>.md` files with `id`, `title`, `query`, `favorite`, `position` and `updated` (ADR-0024); a new Filter goes at the end of the list
- [x] Tasks store, tested: create a Filter (refusing an empty Title or an unparsable Query with a typed error), list Filters in order, and list a Filter's Tasks (Active only, own Tags, Blocked included, in Active's order)
- [x] The bindings expose these, giving a Filter's Tasks as the same row type as Active
- [x] Apple: the bar has a Filters entry last; the Filters list; a create sheet with Title and Query and an inline error; a Filter's list reusing Active's rows, actions and "+"
- [x] Model tests cover creating a Filter and showing its Tasks
- [ ] Checked by eye with `make screenshot` on iPhone and Mac

_Note: checked on iPhone only (`SCREEN=filters|filter`); `make screenshot DEVICE=mac` fails here with "could not create image from window", for the existing `SCREEN=tasks` too. The Mac build and model tests pass._

_Review: still fails the same way on Mac (window capture, likely the screen-recording permission); the iPhone screenshots look right. Left for a human to look at the Filters list and a Filter on the Mac._
