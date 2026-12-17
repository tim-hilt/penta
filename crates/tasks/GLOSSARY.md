# Tasks

The Context for things to do, seen through Filters. App-wide terms (Context, Item, Item ID, Delete, Tag, Device, Cloud Backing, Sync) are in the [App glossary](../../GLOSSARY.md).

## Language

**Task**:
One thing to do, with a Title, a Description, a Priority, Tags and optionally a Due date.
_Avoid_: Todo, item (when meaning a Task specifically)

**Title**:
The one line naming a Task, required; what lists show first. Takes Inline formatting and Web Links only.
_Avoid_: Name, summary

**Inline formatting**:
Emphasis `*…*`, Strong `**…**` and Code `` `…` `` within a line of text.
_Avoid_: Rich text, styling, markup

**Description**:
Markdown text the user writes about a Task, as in a Note: headings, Inline formatting, lists, Web Links, Attachments, code blocks and quotes.
_Avoid_: Note (that is a Context of its own), body, details

**Attachment**:
An Image or a Video shown in a Description, kept beside its Task and Deleted with it, or once no Task's Description shows it any more.
_Avoid_: File, media, embed

**Image**:
A picture Attached to a Task.
_Avoid_: Picture, photo, file

**Video**:
A recording Attached to a Task, viewable in place.
_Avoid_: Movie, clip, file

**Priority**:
How urgent a Task is: P1 (highest) to P4, the default.
_Avoid_: Importance, level

**Due date**:
The optional day a Task is due, with an optional **Due time**. A Due time is a moment in time, kept as such across time zones. Silent until it comes: a Due date alone notifies at 9:00, a Due time at that time, on every Device that has the Task. Nothing is sent for a moment already past when it is set, and Closing the Task or clearing its Due date cancels it. A Task past its Due date is **overdue**, which is only a comparison and never a state. Not a Priority, and a Tag such as `@backlog` stays the user's own marking.
_Avoid_: Deadline, Reminder, Scheduled, Date

### Quick Add

**Quick Add**:
Typing a Task's Title with Shortcuts in it, picked out as they are typed.
_Avoid_: Smart recognition, magic input, natural language input

**Shortcut**:
A part of the typed Title that sets a property instead, like `p1` for a Priority, `@work` for a Tag or `tomorrow` for a Due date. A Due date comes from `today`/`tod`, `tomorrow`/`tom`, a weekday (`mon` to `sun`, the next one) or `2025-06-03`; a Due time from `14:00`, only beside a Due date shortcut. Lowercase only; the last of each kind wins.
_Avoid_: Token, magic input, marker

**Ignore**:
Turning a Shortcut back into plain text of the Title.
_Avoid_: Escape, dismiss, unmark

### Closing

**Open**:
A Task not yet Closed.
_Avoid_: Pending, todo, Active

**Close**:
Ending a Task for good as **Done** (finished) or **Rejected** (given up on, or never meant), with its Open Subtasks. A Closed Task is Deleted, leaving no trace.
_Avoid_: Complete, check off, resolve, cancel, drop, delete

**Revert**:
Taking back the Closes of the moment just past, together, as if they never happened. A Closed Task leaves the lists at once and comes back on Revert.
_Avoid_: Undo, Reopen, restore

### Order

**Manual order**:
The order the user drags a Filter's Tasks into, each Group's apart; Tasks not yet dragged follow at the end.
_Avoid_: Custom order, position

**Subtask order**:
The one order of a Parent's Subtasks, the same in its sheet and in every Filter: the order they are worked on in.
_Avoid_: Sibling order, child order

**Sort**:
A Filter's automatic order by a **Sort key** (Priority or Due date, undated Tasks last) in a **Direction** (Ascending or Descending), Subtasks by their own; Tasks with the same Sort key keep their Manual order, and Subtasks of one Parent always keep their Subtask order. A Filter is either **Sorted** or in Manual order; dragging a Task to a different Sort key puts it in Manual order.
_Avoid_: View, sort order, arrangement

**Group by**:
A Filter's ordered list of Tags splitting its Tasks into Groups, one per Tag, after the Tasks carrying none of them; independent of its Sort. It names only existing Tags: Delete a Tag takes it out of every Group by.
_Avoid_: Project, Section, Category

**Group**:
The Tasks of a Filter carrying one Tag of its Group by, under that Tag's heading, which shows even with no Tasks. A Task carrying several is in each of their Groups, and is dragged only within one.
_Avoid_: Project, Section, bucket

### Filters

**Filter**:
A Title and a Query, showing the Open Tasks the Query matches, in its own Manual order or Sort. Not an Item. Every list of Tasks is a Filter.
_Avoid_: View, smart list, saved search, perspective, Active, Backlog, inbox

**Query**:
The expression a Filter matches Tasks by, on their own Tags and Due date, e.g. `@work & !@in-review` or `(due<=today | !due) & !@backlog`; `due` compares with `today`, `tomorrow` or an ISO date.
_Avoid_: Filter (that is the saved whole), rule, search

**Wildcard**:
A `*` in a Query's Tag, standing for any characters or none, so that it matches every Tag that fits: `@*backlog`, `@*family*`, `@*` for any Tag.
_Avoid_: Glob, pattern, regex

**Filters list**:
Every Filter in the user's order, each with how many Tasks it matches; where Filters are created, edited, reordered and Deleted.
_Avoid_: Filter manager, overview

**Delete a Filter**:
Ending a Filter on every Device; no Task changes.
_Avoid_: Remove, close

### Structure

**Subtask**:
A Task under another Task, its **Parent**. A Task has at most one Parent, at any depth. Dropping a Task onto another in a Filter makes it that one's Subtask.
_Avoid_: Child, nested task, checklist item

**Blocked by**:
A Task is Blocked by another while that one is Open; it can still be Closed.
_Avoid_: Depends on, prerequisite, Link (that is a reference between Items)

**Blocker**:
A Task another is Blocked by.
_Avoid_: Dependency, prerequisite
