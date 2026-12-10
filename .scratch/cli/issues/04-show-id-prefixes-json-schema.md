# 04: `show`, Item ID prefixes, the JSON contract and `schema`

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0043, ADR-0019, ADR-0021

**What to build:** `penta tasks show <id>` prints a whole Task: Title, Priority, Due date, Tags, Parent, Blockers, Subtasks and Description. Every `<id>` accepts a unique prefix of at least 4 characters of an Item ID. The Task object uses the Task file's field names (`id`, `title`, `description`, `priority` 1–4, `tags`, `due`, `parent`, `blocked-by`, `subtasks` in output only), and `penta tasks schema` prints its JSON Schema (draft 2020-12).

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] `show <id>` prints the whole Task as text, and the Task object with `--json`
- [ ] A prefix of at least 4 characters matching one Open Task works; shorter is a usage error (exit 2)
- [ ] An ambiguous prefix is a usage error listing the Tasks it matches; an unknown one is a failure (exit 1)
- [ ] `list` shows each Task's shortest unique prefix (at least 4 characters); JSON always has the full Item ID
- [ ] `tasks schema` prints a draft 2020-12 JSON Schema; tests check every JSON output of `list` and `show` against it
- [ ] `make check` passes
