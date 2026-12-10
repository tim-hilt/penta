# 07: `edit` with flags, `--json` patch and `--markdown`

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0021

**What to build:** `penta tasks edit <id>` changes a Task: flags (`--title`, `--description`, `--priority`, `--due`, `--add-tag`, `--remove-tag`, `--parent`, `--blocked-by`) change single fields; `--json <patch|->` changes only the fields given; `show <id> --markdown` prints the Task's Markdown (front matter and Description) and `edit <id> --markdown -` replaces the Task from Markdown on stdin.

**Blocked by:** 04

**Status:** ready-for-agent

- [ ] Each flag changes its field and nothing else; `--due` can clear the Due date
- [ ] Adding a Tag raises its Relevance; removing one doesn't
- [ ] `--json` with a partial object changes only the fields present; `null` clears an optional field
- [ ] `show --markdown` then `edit --markdown -` with the same text leaves the Task unchanged
- [ ] Input that doesn't read as a Task, or changes `id`, is refused (exit 2) and the Task stays as it was
- [ ] `make check` passes
