# 05: `list` with Filters, Queries and Subtasks

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0024, ADR-0025, ADR-0027

**What to build:** `penta tasks list --filter <title>` shows what that Filter shows, in its Manual order or Sort; `--query <q>` applies a Query of the user's own; together the Query is `&`-ed onto the Filter's. Lines show the ID prefix, Priority (blank for P4), Due date, Title and Tags, with Subtasks indented under their Parent.

**Blocked by:** 04

**Status:** ready-for-agent

- [ ] `--filter <title>` lists the Filter's Tasks in its Manual order or Sort
- [ ] `--query` lists the Tasks the Query matches, Wildcards and `due` included
- [ ] `--filter` and `--query` together narrow the Filter by the Query
- [ ] An unknown Filter Title is a failure (exit 1); an invalid Query is a usage error (exit 2) with the reason
- [ ] Text lines show prefix, Priority (blank for P4), Due date, Title and Tags; Subtasks are indented under their Parent
- [ ] With `--json`, Subtasks appear in their Parent's `subtasks`, in Subtask order
- [ ] `make check` passes
