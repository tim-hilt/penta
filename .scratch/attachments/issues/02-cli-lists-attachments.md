# 02: CLI lists a Task's Attachments

Spec: .scratch/attachments/spec.md
**ADRs:** ADR-0043, ADR-0029, ADR-0044

**What to build:** An agent sees where a Task's Attachments are. `penta tasks show` and `list` with `--json` give each Task an output-only `attachments` field: the absolute paths of the Attachments its Description shows, in the order they appear, only those whose file exists on this Device. Text `show` lists the paths under the Description. The CLI never adds Attachments.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] `show --json` and `list --json` include `attachments` as absolute paths in Description order; a Task without any has `[]`
- [ ] A reference whose file isn't on this Device is left out
- [ ] Text `show` lists the paths under the Description
- [ ] `tasks schema` documents `attachments` as output only; `new --json` or `edit --json` containing it are handled as `subtasks` is
- [ ] `show --markdown` stays byte-exact
- [ ] Tested through the CLI's entry point with a temporary-folder Host, using Images
