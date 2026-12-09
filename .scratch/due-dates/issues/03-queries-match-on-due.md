# 03: Queries match on Due date

Spec: .scratch/due-dates/spec.md
**ADRs:** ADR-0025

**What to build:** A Query can use `due` with `<`, `<=`, `=`, `>=`, `>` against `today`, `tomorrow` or an ISO date, and `!due` for no date, combined with Tags, `&`, `|`, `!` and parentheses; `@due` stays a Tag. Comparison is by local calendar day, the client passing in the current instant and zone, and a Filter updates when the day changes. Bad dates are Query errors. Filters list counts follow. The user can save `(due<=today | !due) & !@backlog`, grouped by `@work` and `@private`, as a Filter on Apple.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Each operator against today, tomorrow and an ISO date
- [ ] `(due<=today | !due) & !@backlog` matches as expected and works as a Filter on Apple, with its count in the Filters list
- [ ] `@due` is an ordinary Tag
- [ ] A Task due 23:30 in one zone falls on the next day in a zone ahead; a Task due 17:00 matches `due<=today` from the morning
- [ ] `due<=2025-99-01` and `due<=soon` are refused
