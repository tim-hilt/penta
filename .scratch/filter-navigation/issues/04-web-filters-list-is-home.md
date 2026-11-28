# 04: Web: the Filters list as Tasks' home

Spec: .scratch/filter-navigation/spec.md
**ADRs:** ADR-0018, ADR-0025

**What to build:** On the web, at every width, the top Filter bar goes and the Tasks Context shows either the Filters list (`/tasks/filters`) or one Filter (`/tasks/filter/<id>`) with a "‹ Filters" back link; the browser's back does the same. `/tasks` opens this browser's last list, else the Filters list. A Deleted shown Filter shows the Filters list; a link's home Filter is as in 01. Resizing switches layouts without a reload. Spec stories 40, 42–45, 48.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The web Tasks model has no bar and no "first Favorite" fallback; launch, Deleted fallback and link home match 01
- [ ] `/tasks` resolves to the last list, else `/tasks/filters`; `Navigation.test.ts` covers it
- [ ] A Filter shows a "‹ Filters" link; opening a Filter pushes a history entry so the browser's back returns
- [ ] The top Filter bar is removed
- [ ] `TasksModel.test.ts` cases for the bar and Favorites start are replaced
- [ ] A browser test: Filters list → Filter → back link returns
