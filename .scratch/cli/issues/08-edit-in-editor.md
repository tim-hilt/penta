# 08: `edit <id>` in `$EDITOR`

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0043

**What to build:** First a spike: does `$EDITOR` (e.g. `/usr/bin/vim` and an editor from Homebrew) run from the app's executable in CLI mode, under the app's sandbox, with its config? If it does, `penta tasks edit <id>` without other arguments opens the Task's Markdown in `$EDITOR` and saves it on quit; if not, it explains to use `show --markdown` and `edit --markdown -`.

**Blocked by:** 02, 07

**Status:** ready-for-agent

- [ ] The spike's result is written into this ticket's Comments
- [ ] If the editor works: `edit <id>` opens a copy of the Markdown, saves it on quit, refuses invalid text keeping the Task, and leaves the Task unchanged when the text is unchanged
- [ ] If not: `edit <id>` alone exits 2 explaining `--markdown -`
- [ ] The standalone build behaves the same as the outcome chosen
- [ ] `make check` passes
