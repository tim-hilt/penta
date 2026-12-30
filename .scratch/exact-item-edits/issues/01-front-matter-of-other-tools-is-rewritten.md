# Front matter written by other tools changes when an Item is saved

Status: needs-triage
Spec: ../spec.md
**ADRs:** ADR-0021

`front_matter::Document` promises that keys it doesn't know keep their value. A flow list or a single-quoted value doesn't: it is read as bare text and written back in double quotes, so the next save of a Note, Task or Bookmark turns `aliases: [x, y]` into the text `aliases: "[x, y]"`, and `q: 'it'` into `q: "'it'"`. Obsidian then no longer sees a list. The comment on `parse` says such a file is unreadable (`None`), which it isn't either.

Possible fix: keep the text of each entry as it was read, and write that back until the entry is set.
