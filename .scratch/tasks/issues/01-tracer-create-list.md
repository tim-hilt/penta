# 01: Tracer: create and list Tasks

Spec: .scratch/tasks/spec.md
**ADRs:** ADR-0017, ADR-0019, ADR-0020, ADR-0021

**What to build:** The Tasks Context stops saying "Coming soon". The Apple app shows the Active list with a switch to the Backlog. The user adds a Task by typing its Title and choosing Active or Backlog (Active by default), and it appears as a Todoist-style row: an empty circle on the left, the Title beside it. Each Task is a plain Markdown file named by its Item ID in a visible `Tasks` folder, with its properties in front matter. Behind this: a front-matter reader and writer in `penta-base` (scalars and block lists only), a new `penta-tasks` crate holding the Tasks store, and a Tasks surface in the bindings.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] `penta-base` reads and writes the front-matter subset (scalars, block lists), round-trip tested
- [x] `penta-tasks` exists, depends only on `penta-base`, and the Makefile's dependency check covers it
- [x] The store creates a Task with a Title and Active or Backlog, refuses an empty or whitespace-only Title, trims it and keeps it to one line
- [x] The store lists the Active Tasks and the Backlog, each tested on a temporary folder
- [x] Each Task is `Tasks/<id>.md` with a front matter of `id`, `title`, `priority` (4), `state`, `order` and `updated`
- [x] The Apple Tasks Context shows the list with an Active/Backlog switch, rows with an empty circle and the Title, an empty state, and adding with the Active/Backlog choice
- [x] `make screenshot` shows the list on mac, ipad and iphone
