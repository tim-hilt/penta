# Renaming a Tag rewrites every Item, Tags keep no ID

Builds on ADR-0023 and ADR-0036.

Items, Group bys and Queries name Tags by name. Rename a Tag rewrites each of them and moves the Tag's Tag Color and Relevance to the new name in `Tags/tags.json`. For Sync it is a Delete of the old name plus an Add of the new one: no rename is recorded.

## Considered Options

- **Tag IDs, names only in the Tags file**: a Rename is one change and Syncs cleanly, but every Item file, Query and Group by would hold IDs. That needs a migration, and files edited by hand would be unreadable.

## Consequences

- The old Tag put on an Item by another Device at the same time comes back, grey, on that Item (as with Delete).
- A Tag Color the other Device changed on the old Tag at the same time is lost.
- Two Devices renaming the same Tag differently at the same time leave both new Tags on the Items.
