# Multiple Windows, each Item open in one

On Mac and iPad the app has any number of Windows. Each one is a complete app: its own Context, open Item, Tasks list, Tag filters, sheets, Command Menu and undo history. Data, Settings, Themes and Cloud Backing are shared by all. An Item is open in at most one Window: opening it anywhere else brings that Window to the front.

This replaces the single window, which was chosen because two Galleries could open the same Drawing and their autosaves overwrite each other. Allowing each Item in one Window only removes that risk without merging edits between Windows.

## Considered Options

- **Keep one window**: safe, but no side-by-side work.
- **Same Item in several Windows, synced live**: every editor (Canvas, Note Body, Task sheet, Reader) would need to take in changes while typing. Too much for the gain.
- **Same Item in several Windows, last save wins**: silently loses edits.

## Consequences

- Per-window state moves out of the shared models into a per-Window one; the shared models keep only data.
- An app-wide record of which Window has which Item open decides where an Item opens; links, notifications, shared files and the Command Menu all go through it.
- Menu commands act on the Window in front.
- iPhone and the web app keep one window.
