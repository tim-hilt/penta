# 08: `edit <id>` in `$EDITOR`

Spec: .scratch/cli/spec.md
**ADRs:** ADR-0043

**What to build:** First a spike: does `$EDITOR` (e.g. `/usr/bin/vim` and an editor from Homebrew) run from the app's executable in CLI mode, under the app's sandbox, with its config? If it does, `penta tasks edit <id>` without other arguments opens the Task's Markdown in `$EDITOR` and saves it on quit; if not, it explains to use `show --markdown` and `edit --markdown -`.

**Blocked by:** 02, 07

**Status:** in-review

- [x] The spike's result is written into this ticket's Comments
- [x] If the editor works: `edit <id>` opens a copy of the Markdown, saves it on quit, refuses invalid text keeping the Task, and leaves the Task unchanged when the text is unchanged
- [x] If not: `edit <id>` alone exits 2 explaining `--markdown -`
- [x] The standalone build behaves the same as the outcome chosen
- [x] `make check` passes

## Comments

- Spike (Debug app, sandboxed, run from a pty): `/usr/bin/vim` works; `:wq` saved the Task. The editor inherits the sandbox: it runs from the container's `TMPDIR`, and reads no `~/.vimrc` (home is denied). Homebrew's `/opt/homebrew/bin/nvim` is refused (`Operation not permitted`), so only system editors run in the app.
- Outcome: `edit <id>` opens `$VISUAL`/`$EDITOR` when stdin is a terminal. Without one, or when the editor fails (such as a Homebrew editor in the sandbox), it explains `show --markdown` and `edit --markdown -`. The standalone build runs the same code, unsandboxed.
