# The `penta` CLI: Tasks and Cloud Backing from a terminal

Status: ready-for-agent
**ADRs:** ADR-0043, ADR-0020, ADR-0021, ADR-0025, ADR-0026, ADR-0012

## Problem Statement

Tasks can only be reached through the app's window. From a terminal, a shell script or an AI agent, there is no way to list, create, edit or Close a Task, and no way to Connect or Sync. A headless machine, such as a Linux server running agents, cannot reach the user's Tasks at all.

## Solution

A `penta` CLI that works equally well for people and for agents. It reads well as text, and every command has a JSON form whose shape never changes. On desktop it is the app's own executable: run with a subcommand, it works on the Device's own Tasks, Sync state and credentials without showing a window (ADR-0043). On a machine without the desktop app, a standalone build of the same code is a Device of its own and Syncs through WebDAV.

```
penta help | --help | --version
penta cloud connect --provider webdav --url <url> --user <user> [--password-stdin]
penta cloud disconnect
penta cloud status
penta sync
penta tasks list [--filter <title>] [--query <q>]
penta tasks show <id>
penta tasks new "<Title with Quick Add Shortcuts>" [--description --priority --tag --due --parent --blocked-by] | --json <json|->
penta tasks edit <id> [field flags | --add-tag/--remove-tag | --json <patch|-> | --markdown -]
penta tasks done <id>
penta tasks reject <id>
penta tasks schema
```

Every command accepts `--json`.

## User Stories

### Getting it

1. As a Mac user, I want the CLI to come with the app, so that I install nothing else.
2. As a Mac user, I want a Settings button that puts `penta` on my `PATH`, so that I can type `penta` in any terminal.
3. As a Mac user, I want `penta` with no subcommand to open the app, as `code` does, so that Finder, the Dock and Xcode keep working.
4. As a Linux server user, I want a standalone `penta` binary, so that I can use my Tasks where no desktop app runs.
5. As any user, I want `penta --version`, so that I can tell which build I run.
6. As any user, I want `penta help` and `--help` on every subcommand, so that I learn the CLI without the docs.

### One Device with the app

7. As a Mac user, I want a Task made with the CLI to show up in the open app without any Sync, so that the CLI and the app feel like one tool.
8. As a Mac user, I want a Task edited in the app to be what the CLI shows next, so that both always agree.
9. As a Mac user, I want the CLI to work while the app is closed, so that scripts don't depend on a window.
10. As a Mac user, I want the CLI to use the Cloud Provider I Connected in the app, so that I Connect only once.
11. As a Mac user, I want the app and the CLI never to Sync at the same time, so that they never fight over files.
12. As a Mac user, I want the app never to read a half-written Task file, so that a CLI write can't break what the app shows.

### Listing and showing

13. As a user, I want `penta tasks list` to show every Open Task, so that I see everything at a glance.
14. As a user, I want each line to show the ID prefix, the Priority (blank for P4), the Due date, the Title and the Tags, so that one line tells me what I need.
15. As a user, I want Subtasks indented under their Parent, so that I see the structure.
16. As a user, I want `--filter <title>` to show what that Filter shows, in its Manual order or Sort, so that my Filters work in the terminal too.
17. As a user, I want `--query '@work & due<=today'` to apply a Query of my own, so that I can ask ad-hoc questions.
18. As a user, I want `--filter` and `--query` together to narrow the Filter by the Query, so that I can refine a Filter for one call.
19. As a user, I want an unknown Filter Title or an invalid Query refused with the reason, so that I can fix my call.
20. As a user, I want `penta tasks show <id>` to print the Task's Title, Priority, Due date, Tags, Parent, Blockers, Subtasks and Description, so that I can read the whole Task.
21. As an agent, I want `list --json` and `show --json` to print the full Task objects, so that I can parse them reliably.

### Item IDs

22. As a user, I want to refer to a Task by any unique prefix of at least 4 characters of its Item ID, so that I don't type 12 characters.
23. As a user, I want the shortest unique prefix shown in `list`, so that I know what to type.
24. As a user, I want an ambiguous prefix refused with the Tasks it matches, so that I can pick the right one.
25. As an agent, I want the full Item ID in every JSON output, so that my references never become ambiguous later.

### Creating

26. As a user, I want `penta tasks new "Call mum p1 @family tomorrow 18:00"` to read Quick Add Shortcuts as the app does, so that I type a Task as fast as in the app.
27. As a user, I want `--description`, `--priority`, `--tag`, `--due`, `--parent` and `--blocked-by` to set fields directly, overriding Shortcuts, so that I can be exact.
28. As an agent, I want `new --json '<object>'` or `--json -` from stdin, so that I can create a Task from structured data.
29. As a user, I want the new Task's Item ID printed, so that I can refer to it next.
30. As a user, I want a Task with a `--parent` to become that Task's last Subtask, so that it lands where the app would put it.
31. As a user, I want a Title that is empty after Shortcuts refused, so that no Task is made by mistake.

### Editing

32. As a user, I want `penta tasks edit <id>` alone to open the Task's Markdown in `$EDITOR` and save it when I quit, so that I edit as with any file (only if it works under the sandbox).
33. As a user, I want an edited file that no longer reads as a Task refused, with the original kept, so that a typo can't break the Task.
34. As a user, I want flags (`--title`, `--description`, `--priority`, `--due`, `--add-tag`, `--remove-tag`, `--parent`, `--blocked-by`) to change single fields, so that scripts edit without an editor.
35. As an agent, I want `edit <id> --json <patch>` to change only the fields given, so that I don't resend the whole Task.
36. As an agent, I want `edit <id> --markdown -` to replace the Task from Markdown on stdin, and `show <id> --markdown` to print it, so that I can round-trip the file's own form.
37. As a user, I want adding a Tag to raise its Relevance, as in the app, so that the app's Tag suggestions stay right.

### Closing

38. As a user, I want `penta tasks done <id>` to Close a Task as Done, so that I can finish things from the terminal.
39. As a user, I want `penta tasks reject <id>` to Close a Task as Rejected, so that I can give things up from the terminal.
40. As a user, I want a Close to take its Open Subtasks with it and print every Task it Closed, so that I know what went.
41. As a user, I want a Close to take effect at once, so that no hidden Revert window lingers in a CLI.

### Schema and errors

42. As an agent, I want `penta tasks schema` to print a JSON Schema (draft 2020-12) of the Task object, so that I know what `--json` accepts and returns.
43. As an agent, I want the JSON to use the Task file's own field names, so that the files and the CLI speak the same language.
44. As an agent, I want exit code 0 for success, 1 for a failure and 2 for a usage error, so that I can branch on the result.
45. As an agent, I want errors as `{"error": "…"}` on stdout with `--json`, and as text on stderr otherwise, so that I always get one parseable answer.

### Cloud Backing

46. As a server user, I want `penta cloud connect --provider webdav --url … --user …` to prompt for my password, so that it never ends up in my shell history or in `ps`.
47. As a script, I want `--password-stdin`, so that I can Connect without a prompt.
48. As a user, I want an `http://` URL, a wrong password or a non-WebDAV server refused with the app's wording, so that I know what to fix.
49. As a user, I want Connecting to Sync at once and merge what the Device has with what the server has, as the app does, so that nothing is lost.
50. As a user, I want `penta cloud disconnect` to stop Cloud Backing and keep every Task on the Device, as Disconnect does in the app.
51. As a user, I want `penta cloud status` to show the Cloud Provider, the server, the last Sync and any error, so that I know whether my Tasks are backed.
52. As a user, I want `penta sync` to run one Sync now and report what it did, so that I can pull before I look.
53. As a user, I want every command that changes a Task to Sync afterwards, so that my other Devices see it without me asking.
54. As a user, I want a failed Sync after a change to keep the change and report the failure, so that being offline costs nothing.
55. As a server user, I want my WebDAV password kept in a file only I can read, so that it is not exposed to other users.

## Implementation Decisions

- **One crate for the CLI.** A new Rust crate over `penta-tasks` and `penta-cloud`, with no dependencies of its own and arguments parsed by hand. It is a deep module with one entry point: run with the arguments, stdin, stdout and stderr, and a Host; return the exit code.
- **The Host is the only platform seam.** It provides the Tasks folder, the Sync state folder, and loading, saving and clearing the WebDAV account (URL, username, password).
  - **Apple:** Swift implements it over the app's `CloudCredentials` (URL and username in the app's defaults, the password in the Keychain) and its Documents folders. It reaches Rust as a UniFFI callback interface through the bindings.
  - **Standalone:** folders under `$XDG_DATA_HOME/penta` and the account in a `0600` file there.
- **CLI mode in the app.** The app's entry point checks the first argument before starting SwiftUI. For `tasks`, `sync`, `cloud`, `help`, `--help` and `--version` it runs the CLI and exits with its code. Anything else, including no arguments and `-UITesting…` arguments, starts the app as before.
- **Standalone binary.** A thin `main` over the same crate. It is built by `make`, and its archives are release artifacts.
- **Install button.** Settings gains a button that links the app's executable into a `PATH` folder (Mac only).
- **Storage.** Nothing moves. On Apple the CLI uses the same Documents folders and Sync state as the app (ADR-0043). There is no app group and no migration.
- **Sync.**
  - **One Sync per run.** `penta sync`, `cloud connect` and every command that changes something run one Sync over all Context folders with the existing engine, the same one the app's Sync loop uses.
  - **Lock.** An exclusive file lock in the Sync state folder is taken by both the CLI and the app's Sync loop. The CLI waits for it briefly, then reports Sync as busy. A change is always saved before Syncing, so a busy or failed Sync loses nothing.
  - **No background process.**
- **Writes.** Task files are written atomically: write a temporary file, then rename it into place.
- **App reload.** The app watches the Tasks folder, as Drawings already do, and reloads the Tasks that changed.
- **Closing.** `done` and `reject` call the store's Close and then commit at once. There is no Revert window.
- **Item ID prefixes** of at least 4 characters are resolved against the Open Tasks. An ambiguous prefix is a usage error (exit 2) that lists the candidates.
- **`list` defaults.**
  - **Base.** It starts from the Query `*` in creation order.
  - **Filters.** `--filter` uses that Filter's Query and its Manual order or Sort.
  - **Queries.** `--query` is `&`-ed onto the Filter's Query.
- **Quick Add.** The `new` command's positional Title goes through the app's Quick Add; flags override what Shortcuts set.
- **JSON contract.**
  - **Shape.** One Task object with the Task file's field names: `id`, `title`, `description`, `priority` (1–4), `tags`, `due`, `parent`, `blocked-by`, and `subtasks` in output only.
  - **Input.** `new` takes it without `id`. `edit --json` takes a partial object and changes only the fields present.
  - **Schema.** `tasks schema` prints the JSON Schema (draft 2020-12) of that object.
  - **Stability.** Once released, the shape only grows.
- **Sandbox limits.** Input comes from stdin (`-`) or inline text, never from a file path. `edit <id>` with no flags opens `$EDITOR` only if a first spike shows it works under the sandbox; otherwise it explains to use `--markdown -`.
- **Exit codes and errors.** `0` for success, `1` for a failure, `2` for a usage error. Error text goes to stderr; with `--json`, `{"error": "…"}` goes to stdout.
- **WebDAV only.** `cloud connect` refuses any other `--provider`. The password comes from a prompt with echo off, or from `--password-stdin`.

## Testing Decisions

- **Good tests run the CLI as a user would.** They call the entry point with arguments and stdin, a temporary-directory Host and a directory standing in for the WebDAV server, then check stdout, stderr, the exit code and what ends up in the Task files. They never test argument-parsing internals.
- **One seam: the CLI crate's entry point.** Its tests live in its source files, as the project's Rust tests do. They cover every command, the JSON contract against `tasks schema`, prefixes, exit codes, Quick Add, Close with Subtasks, and Sync (connect, after a change, while locked, offline).
- **Prior art.**
  - The Tasks store's tests (temporary Tasks folders, creating, editing and closing Tasks).
  - The cloud crate's Sync tests, which Sync against a directory storage.
  - The cloud crate's fake HTTP server for WebDAV answers.
- **Apple side.**
  - A unit test that the Swift Host reads and writes the same account the app's `CloudCredentials` does.
  - A unit test that the entry point sends subcommands to the CLI and everything else to the app.
  - A UI test that a Task written to the Tasks folder outside the app appears in the open app.
- **Lock.** A Rust test that the cloud crate's Sync loop and a one-shot Sync never run at once.

## Out of Scope

- Notes, Drawings, Bookmarks and Books in the CLI.
- Google Drive, OneDrive and iCloud Drive in the CLI.
- A daemon or `sync start/stop`.
- Keeping Closed Tasks on disk, and Revert in the CLI.
- Shell completions, Homebrew, Windows.
- Filters management (create, edit, Delete) and Tag management (Tag Color, Delete a Tag).
- Moving data into an app group container.

## Further Notes

- **App sees CLI Connect changes on coming to the front.** The grilling did not settle how the running app notices that the CLI Connected or Disconnected. Re-reading the Connection when the app comes to the front is the smallest answer.
- **Measure CLI-mode startup.** Time a run of the real app executable in CLI mode once it exists. A probe binary linking SwiftUI and AppKit took 5.8 ms against 2.4 ms without them.
- **Developer ID now, App Store later.** The Mac app ships with Developer ID for now. Nothing here should rule out the App Store, where the single sandboxed executable is already compliant.
