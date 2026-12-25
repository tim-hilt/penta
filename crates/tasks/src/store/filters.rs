//! Filters (ADR-0024): `Filters/<id>.md` beside the Tasks folder, each a Title
//! and a Query over the Open Tasks, optionally Grouped by Tags (ADR-0027).

use super::{
    Anchor, Error, Group, Node, Nodes, Task, Tasks, compare_positions, end_key, in_subtask_order,
};
use super::{place, place_among, rows_of};
use crate::due::Now;
use crate::query::{self, Query, QueryError};
use crate::quick_add::QuickAdd;
use penta_base::clock::{iso8601, now_ms};
use penta_base::front_matter::{Document, Value};
use penta_base::item_id::ItemId;
use penta_base::random::Entropy;
use penta_base::tag;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::io;
use std::iter;
use std::path::PathBuf;
use std::sync::Arc;

/// What a Filter orders by: the Sort key of a `FilterSort`. A new key is one
/// more variant here and in `FilterSort`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterSortKey {
    Manual,
    Priority,
    Due,
}

impl FilterSortKey {
    /// Every key, in the order a menu lists them.
    pub const ALL: [Self; 3] = [Self::Manual, Self::Priority, Self::Due];
}

/// Which end of a Sort key comes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// P1 first, the soonest Due date first.
    Ascending,
    /// P4 first, the latest Due date first.
    Descending,
}

/// How a Filter orders its Tasks (ADR-0025). Stored as one scalar (`sort`), so
/// key and Direction merge as a pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterSort {
    /// By the Filter's places, see `Tasks::move_in_filter`.
    Manual,
    /// By Priority; Tasks of one Priority keep their Manual order.
    Priority(Direction),
    /// By Due date, undated Tasks last in either Direction; Tasks of one day
    /// (or none) keep their Manual order. The day is the one the Due date
    /// falls on in the client's zone, as for Queries.
    Due(Direction),
}

/// Where a Task falls in a Sort: lower is first, equal ranks are one key.
type Rank = (bool, i64);

impl FilterSort {
    pub fn key(self) -> FilterSortKey {
        match self {
            Self::Manual => FilterSortKey::Manual,
            Self::Priority(_) => FilterSortKey::Priority,
            Self::Due(_) => FilterSortKey::Due,
        }
    }

    /// This Sort with another key: the same Direction if the key stays, else
    /// the key's default (Ascending).
    #[must_use]
    pub fn with_key(self, key: FilterSortKey) -> Self {
        if self.key() == key {
            return self;
        }
        match key {
            FilterSortKey::Manual => Self::Manual,
            FilterSortKey::Priority => Self::Priority(Direction::Ascending),
            FilterSortKey::Due => Self::Due(Direction::Ascending),
        }
    }

    /// The file's value; an absent or unknown one is Manual (a later Sort key
    /// must not break an older Device).
    fn read(value: Option<&str>) -> Self {
        match value {
            Some("priority ascending") => Self::Priority(Direction::Ascending),
            Some("priority descending") => Self::Priority(Direction::Descending),
            Some("due ascending") => Self::Due(Direction::Ascending),
            Some("due descending") => Self::Due(Direction::Descending),
            _ => Self::Manual,
        }
    }

    fn write(self, file: &mut Document) {
        match self {
            Self::Manual => file.remove("sort"),
            Self::Priority(Direction::Ascending) => file.set_scalar("sort", "priority ascending"),
            Self::Priority(Direction::Descending) => file.set_scalar("sort", "priority descending"),
            Self::Due(Direction::Ascending) => file.set_scalar("sort", "due ascending"),
            Self::Due(Direction::Descending) => file.set_scalar("sort", "due descending"),
        }
    }

    /// The position of `task` among the others, its day judged in the zone of
    /// `now`: lower is first.
    fn rank(self, task: &Task, now: Now) -> Rank {
        let signed = |direction, value: i64| match direction {
            Direction::Ascending => value,
            Direction::Descending => -value,
        };
        match self {
            Self::Manual => (false, 0),
            Self::Priority(direction) => (false, signed(direction, i64::from(task.priority))),
            Self::Due(direction) => match task.due {
                Some(due) => {
                    let day = due.day_in(now.offset_minutes);
                    (false, signed(direction, day.epoch_days()))
                }
                None => (true, 0),
            },
        }
    }
}

/// A saved Query, as the Filters list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filter {
    pub id: String,
    pub title: String,
    /// As the user typed it.
    pub query: String,
    pub sort: FilterSort,
    /// The Tags the Filter's Tasks are split by, in the order of their Groups,
    /// without `@`; none if it isn't Grouped.
    pub group_by: Vec<String>,
    /// How many Open Tasks the Query matches.
    pub matches: u32,
    /// Why the stored Query can't be read (a hand edit, a newer Device); such a
    /// Filter matches nothing until it is edited.
    pub error: Option<String>,
}

/// A Filter's own order (ADR-0027): per Group, by its Tag (none for the Tasks
/// without a Group), a place per Task ID, see `in_filter_order`.
pub(super) type Places = HashMap<Option<String>, Vec<(String, f64)>>;

/// A Filter with its place in the Filters list.
pub(super) struct Stored {
    pub(super) filter: Filter,
    pub(super) position: f64,
    pub(super) places: Places,
}

impl Tasks {
    /// The folder's name, beside the Tasks folder in the app's storage and in
    /// the cloud.
    pub const FILTERS_FOLDER: &'static str = "Filters";

    /// Creates a Filter at the end of the Filters list. The Title is trimmed and
    /// kept to one line (as a Task's). `group_by` is typed as `@work @private`,
    /// see `check_group_by`. Fails with `EmptyFilterTitle`, `InvalidQuery` or
    /// a Group-by error before saving anything. `now` is what the Query's
    /// dates are judged by, for the match count.
    pub fn create_filter(
        &self,
        title: &str,
        query: &str,
        group_by: &str,
        now: Now,
    ) -> Result<Filter, Error> {
        let title = checked(title, query)?;
        let group_by = self.check_group_by(group_by)?;
        let positions: Vec<f64> = self.stored_filters()?.iter().map(|s| s.position).collect();
        let position = end_key(&positions);
        let mut entropy = Entropy::from_system();
        loop {
            let id = ItemId::new(&mut entropy);
            let path = self.filter_path(&id);
            if self.files.exists(&path) {
                continue;
            }
            let mut file = Document::default();
            file.set_scalar("id", id.as_str());
            file.set_scalar("title", &title);
            file.set_scalar("query", query);
            write_group_by(&mut file, &group_by);
            file.set_scalar("position", position.to_string());
            file.set_scalar("updated", iso8601(now_ms()));
            self.files.write(&path, &file.render())?;
            return Ok(self.filter(id.as_str(), now)?);
        }
    }

    /// Changes the Title, Query and Group by of the Filter `id`, which keeps its
    /// place and order. A Tag newly in Group by starts its Group
    /// in the order the Filter showed before; one taken out loses its Group's
    /// order. Refuses what `create_filter` refuses, before saving anything,
    /// and fails with `NotFound` if there is no such Filter. `now` is what
    /// the Query's dates are judged by.
    pub fn edit_filter(
        &self,
        id: &str,
        title: &str,
        query: &str,
        group_by: &str,
        now: Now,
    ) -> Result<Filter, Error> {
        let title = checked(title, query)?;
        let group_by = self.check_group_by(group_by)?;
        let seeds = self.seeded_places(id, query, &group_by, now)?;
        self.rewrite_filter(id, now, |file| {
            file.set_scalar("title", &title);
            file.set_scalar("query", query);
            write_group_by(file, &group_by);
            let mut places = places_of(file);
            places.extend(seeds);
            set_places(file, &places);
        })?;
        Ok(self.filter(id, now)?)
    }

    /// Moves the Filter `id` before the Filter `before` in the Filters list, or
    /// to its end if that is `None`; a drop where it already is changes
    /// nothing. Usually only its file is written, as for Tasks (see `place`).
    /// Fails with `NotFound` for an unknown Filter or a `before` that isn't in
    /// the list.
    pub fn move_filter(&self, id: &str, before: Option<&str>) -> io::Result<()> {
        let mut order = self.stored_filters()?;
        let from = (order.iter().position(|s| s.filter.id == id)).ok_or(io::ErrorKind::NotFound)?;
        if before == Some(id) {
            return Ok(());
        }
        order.remove(from);
        let to = match before {
            None => order.len(),
            Some(b) => {
                (order.iter().position(|s| s.filter.id == b)).ok_or(io::ErrorKind::NotFound)?
            }
        };
        if to == from {
            return Ok(());
        }
        let positions: Vec<f64> = order.iter().map(|s| s.position).collect();
        let placement = place(&positions, to);
        for (at, position) in placement.shifted {
            self.set_position(&order[at].filter.id, position)?;
        }
        self.set_position(id, placement.position)
    }

    /// Deletes the Filter `id`. No Task changes. Fails with `NotFound` if there
    /// is no such Filter.
    pub fn delete_filter(&self, id: &str) -> io::Result<()> {
        self.files.remove(&self.filter_path(&filter_id(id)?))
    }

    /// Every Filter in the Filters list's order, with how many Open Tasks it
    /// matches, the Query's dates judged by `now`.
    pub fn filters(&self, now: Now) -> io::Result<Vec<Filter>> {
        let stored = self.stored_filters()?;
        let nodes = self.shown()?;
        let open: Vec<&Node> = nodes.values().map(Arc::as_ref).collect();
        Ok(stored
            .into_iter()
            .map(|s| described(s.filter, &open, now))
            .collect())
    }

    /// The id and Title of every Filter in the Filters list's order, without
    /// counting the Tasks they match: cheap enough to ask on every keystroke.
    pub fn filter_titles(&self) -> io::Result<Vec<(String, String)>> {
        Ok((self.stored_filters()?.into_iter())
            .map(|s| (s.filter.id, s.filter.title))
            .collect())
    }

    fn filter(&self, id: &str, now: Now) -> io::Result<Filter> {
        (self.filters(now)?.into_iter())
            .find(|f| f.id == id)
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }

    /// The Groups of the Filter `id`, in display order: first the one without
    /// a Tag (even if empty) holding the Open Tasks carrying none of the
    /// Filter's Group-by Tags, then one per Group-by Tag (even if empty) with
    /// the Tasks carrying it, so a Task with several is in several Groups.
    /// Open Tasks are those the Filter matches: each matched on its own Tags,
    /// Blocked ones, Subtasks and Backlog Tasks included. In every Group the
    /// Tasks with a place come first in the Filter's order, then the others by
    /// `created`; if the Filter is Sorted, then by that, Tasks of one key
    /// keeping that order; the Subtasks of one Parent keep their Subtask
    /// order among themselves. A Query that can't be read matches nothing; its
    /// dates are judged by `now`. Fails with `NotFound` if there is no such
    /// Filter.
    pub fn filter_groups(&self, id: &str, now: Now) -> io::Result<Vec<Group>> {
        let filter = self.stored_filter(id)?;
        let nodes = self.shown()?;
        Ok(shown_groups(&nodes, &filter, now)
            .into_iter()
            .map(|(tag, found)| Group {
                tag,
                rows: rows_of(&nodes, found),
            })
            .collect())
    }

    /// The Filter to show the Open Task `task` in: `preferred` if that one
    /// shows it, else the first in the Filters list's order that does; none if
    /// no Filter does. The Queries' dates are judged by `now`.
    pub fn filter_showing(
        &self,
        task: &str,
        preferred: Option<&str>,
        now: Now,
    ) -> io::Result<Option<String>> {
        let nodes = self.shown()?;
        let Some(node) = nodes.get(task) else {
            return Ok(None);
        };
        let mut showing: Vec<String> = (self.stored_filters()?.into_iter())
            .filter(|s| !matching(vec![node], &s.filter.query, now).is_empty())
            .map(|s| s.filter.id)
            .collect();
        let at = (showing.iter().position(|id| Some(id.as_str()) == preferred)).unwrap_or(0);
        Ok((at < showing.len()).then(|| showing.swap_remove(at)))
    }

    /// Quick Add for a new Task in the Filter `filter`: it starts with the Tags
    /// a Task needs to stay there (see `Query::required_tags`) typed as
    /// Shortcuts, so that the user can change them. Empty for no such Filter
    /// (as on the Filters list) or one whose Query can't be read.
    pub fn new_quick_add(&self, filter: Option<&str>) -> io::Result<QuickAdd> {
        let mut quick_add = QuickAdd::new();
        let stored = match filter {
            Some(id) => (self.stored_filters()?.into_iter()).find(|s| s.filter.id == id),
            None => None,
        };
        if let Some(query) = stored.and_then(|s| Query::parse(&s.filter.query).ok()) {
            let typed: String = (query.required_tags().iter())
                .map(|tag| format!("@{tag} "))
                .collect();
            quick_add.replace(0, 0, &typed);
        }
        Ok(quick_add)
    }

    /// Moves the Task `task` before the Task `before` in the Group `group` of
    /// the Filter `id` (none: among the Tasks without a Group), or to the end
    /// of it if `before` is `None`; a drop where it already is changes nothing.
    /// Only that Group's order changes. Usually only the moved Task gets a
    /// place in the Filter's file, as for Tasks (see `place`). If another Task
    /// shown in the Group has none yet, or the Subtask order refilled the
    /// rows, every Task shown in it gets one, in one write.
    ///
    /// In a Sorted Filter a drop between Tasks of the moved Task's own key
    /// keeps the Sort and places it among those. Any other drop gives every
    /// Task shown in every Group a place in the order shown with the drop
    /// applied, and turns the Filter Manual, in the same write.
    ///
    /// A Subtask dropped past a sibling shown also moves in its Subtask order,
    /// to just after the last sibling it now follows, or before the first
    /// it now precedes; that writes its Task file (and those sharing its key).
    /// Fails with `NotFound` for an unknown Filter, a `group` the Filter
    /// doesn't have, or a `task` or `before` the Group doesn't show. The
    /// Filter's dates are judged by `now`, here and in the next two.
    pub fn move_in_filter(
        &self,
        id: &str,
        group: Option<&str>,
        task: &str,
        before: Option<&str>,
        now: Now,
    ) -> io::Result<()> {
        let mut filter = self.stored_filter(id)?;
        let sort = filter.filter.sort;
        let nodes = self.shown()?;
        let mut groups = shown_groups(&nodes, &filter, now);
        let group_at = (groups.iter().position(|(tag, _)| tag.as_deref() == group))
            .ok_or(io::ErrorKind::NotFound)?;
        let (group_tag, mut shown) = groups.remove(group_at);
        let from = (shown.iter().position(|n| n.task.id == task)).ok_or(io::ErrorKind::NotFound)?;
        if before == Some(task) {
            return Ok(());
        }
        let moved = shown.remove(from);
        let to = match before {
            None => shown.len(),
            Some(b) => {
                (shown.iter().position(|n| n.task.id == b)).ok_or(io::ErrorKind::NotFound)?
            }
        };
        if to == from {
            return Ok(());
        }
        let rank = |n: &Node| sort.rank(&n.task, now);
        let own = rank(moved);
        let in_own_key = sort != FilterSort::Manual
            && shown[..to].last().is_none_or(|n| rank(n) <= own)
            && shown.get(to).is_none_or(|n| rank(n) >= own);
        let own_places = filter.places.remove(&group_tag).unwrap_or_default();
        let moved_places = if in_own_key {
            let (own_key, at) = among_own_key(&shown, to, own, rank);
            placed_at(&own_places, &own_key, at, task)
        } else {
            placed_at(&own_places, &shown, to, task)
        };
        let turns_manual = sort != FilterSort::Manual && !in_own_key;
        let mut places = filter.places;
        if turns_manual {
            places.extend(
                groups
                    .iter()
                    .map(|(tag, rows)| (tag.clone(), numbered(rows))),
            );
        }
        places.insert(group_tag, moved_places);
        self.rewrite_filter(id, now, |file| {
            set_places(file, &places);
            if turns_manual {
                FilterSort::Manual.write(file);
            }
        })?;

        let Some(parent) = moved.task.parent.as_deref() else {
            return Ok(());
        };
        let is_sibling = |n: &&&Node| n.task.parent.as_deref() == Some(parent);
        let passed = shown[..from].iter().filter(is_sibling).count()
            != shown[..to].iter().filter(is_sibling).count();
        let follows = shown[..to].iter().rfind(is_sibling);
        let precedes = shown[to..].iter().find(is_sibling);
        let anchor = match (follows, precedes) {
            _ if !passed => return Ok(()),
            (Some(n), _) => Anchor::After(&n.task.id),
            (None, Some(n)) => Anchor::Before(&n.task.id),
            (None, None) => return Ok(()),
        };
        self.place_subtask(&nodes, moved, parent, anchor)
            .map_err(Error::into_io)
    }

    /// Drops `task` onto `parent` in the Group `group` of the Filter `id`:
    /// `task` becomes a Subtask of `parent` (see `make_subtask`) and, in
    /// Manual order, moves just below the last row of `parent` and its
    /// Subtasks at any depth. A Sorted Filter keeps its Sort. Fails as
    /// `make_subtask` does, or with `NotFound` for an unknown Filter, before
    /// saving anything.
    pub fn make_subtask_in_filter(
        &self,
        id: &str,
        group: Option<&str>,
        task: &str,
        parent: &str,
        now: Now,
    ) -> Result<(), Error> {
        let filter = self.stored_filter(id)?;
        self.make_subtask(task, parent)?;
        if filter.filter.sort != FilterSort::Manual {
            return Ok(());
        }
        let nodes = self.shown()?;
        let groups = shown_groups(&nodes, &filter, now);
        let Some((_, rows)) = groups.iter().find(|(tag, _)| tag.as_deref() == group) else {
            return Ok(());
        };
        if !rows.iter().any(|n| n.task.id == task) {
            return Ok(());
        }
        let subtree = |root| -> HashSet<String> {
            (super::open_subtree(&nodes, root).iter())
                .map(ToString::to_string)
                .collect()
        };
        let (own, family) = (subtree(task), subtree(parent));
        // Its own Subtasks are no place to land, and `task` is in `family` now.
        let others: Vec<&str> = (rows.iter())
            .map(|n| n.task.id.as_str())
            .filter(|r| !own.contains(*r))
            .collect();
        let Some(last) = others.iter().rposition(|r| family.contains(*r)) else {
            return Ok(());
        };
        Ok(self.move_in_filter(id, group, task, others.get(last + 1).copied(), now)?)
    }

    /// Sorts the Filter `id`. Manual keeps the order shown: every Task shown
    /// in every Group gets a place for it. A key from Manual discards the
    /// places; a new key or Direction keeps them, so the Tasks of one key stay
    /// in their order. Writes no Task file. The Filter's dates
    /// are judged by `now`. Fails with `NotFound` if there is no such Filter.
    pub fn set_sort(&self, id: &str, sort: FilterSort, now: Now) -> io::Result<()> {
        let filter = self.stored_filter(id)?;
        let was = filter.filter.sort;
        let places = match (sort, was) {
            (FilterSort::Manual, FilterSort::Manual)
            | (
                FilterSort::Priority(_) | FilterSort::Due(_),
                FilterSort::Priority(_) | FilterSort::Due(_),
            ) => filter.places,
            (_, FilterSort::Manual) => Places::new(),
            (FilterSort::Manual, _) => {
                let nodes = self.shown()?;
                (shown_groups(&nodes, &filter, now).into_iter())
                    .map(|(tag, rows)| (tag, numbered(&rows)))
                    .collect()
            }
        };
        self.rewrite_filter(id, now, |file| {
            set_places(file, &places);
            sort.write(file);
        })
    }

    /// Checks a Query text without saving: the Tags it names, Wildcards
    /// included, that fit no known Tag (marked as such, and no reason to
    /// refuse it), or why it can't be read.
    pub fn check_query(&self, text: &str) -> Result<Vec<String>, QueryError> {
        let tags = self.tags.read();
        let known: Vec<&str> = tags.names().collect();
        Ok(Query::parse(text)?.unmatched(&known))
    }

    /// Checks a Group-by text without saving: the Tags it lists, in order and
    /// without repeats, or why it can't be read. Each Tag is typed with or
    /// without `@`, separated by whitespace; empty text lists none. Fails with
    /// `UnknownGroupByTag` for a Tag that doesn't exist, and
    /// `InvalidGroupByTag` for a Wildcard or anything else that isn't a Tag.
    pub fn check_group_by(&self, text: &str) -> Result<Vec<String>, Error> {
        let known = self.tags.read();
        let mut tags: Vec<String> = Vec::new();
        for word in text.split_whitespace() {
            let tag = word.strip_prefix('@').unwrap_or(word);
            if !penta_base::tag::is_valid(tag) {
                return Err(Error::InvalidGroupByTag(word.to_owned()));
            }
            if !known.contains(tag) {
                return Err(Error::UnknownGroupByTag(tag.to_owned()));
            }
            if !tags.iter().any(|t| t == tag) {
                tags.push(tag.to_owned());
            }
        }
        Ok(tags)
    }

    /// The known Tags to suggest for the Tag being typed at the end of the Query
    /// `text`, as `suggest_tags` does; none if it doesn't end in one. Picking
    /// one gives `query::complete_tag`.
    pub fn suggest_query_tags(&self, text: &str) -> io::Result<Vec<String>> {
        self.suggest_unfinished(text, &[])
    }

    /// `suggest_query_tags` for a Group-by text, without the Tags listed in it
    /// before.
    pub fn suggest_group_by_tags(&self, text: &str) -> io::Result<Vec<String>> {
        let before = text.rsplit_once('@').map_or("", |(before, _)| before);
        let listed: Vec<String> = (before.split_whitespace())
            .map(|word| word.trim_start_matches('@').to_owned())
            .collect();
        self.suggest_unfinished(text, &listed)
    }

    fn suggest_unfinished(&self, text: &str, leave_out: &[String]) -> io::Result<Vec<String>> {
        let Some(typed) = query::unfinished_tag(text) else {
            return Ok(Vec::new());
        };
        Ok(self.suggest_tags(typed, leave_out)?.matches)
    }

    /// The places of the Groups `group_by` adds to the Filter `id`, so that each
    /// starts in the order the Filter showed before (a Task of several Groups
    /// at its first place); Tasks it didn't show follow in the order created.
    fn seeded_places(
        &self,
        id: &str,
        query: &str,
        group_by: &[String],
        now: Now,
    ) -> io::Result<Places> {
        let filter = self.stored_filter(id)?;
        let added: Vec<&String> = (group_by.iter())
            .filter(|tag| !filter.filter.group_by.contains(tag))
            .collect();
        if added.is_empty() {
            return Ok(Places::new());
        }
        let nodes = self.shown()?;
        let mut shown_at: HashMap<&str, usize> = HashMap::new();
        for (_, rows) in shown_groups(&nodes, &filter, now) {
            for n in rows {
                let next = shown_at.len();
                shown_at.entry(n.task.id.as_str()).or_insert(next);
            }
        }
        let mut found = matching(by_creation(&nodes), query, now);
        found.sort_by_key(|n| {
            shown_at
                .get(n.task.id.as_str())
                .copied()
                .unwrap_or(usize::MAX)
        });
        Ok(added
            .into_iter()
            .map(|tag| {
                let members: Vec<&Node> = (found.iter().copied())
                    .filter(|n| is_in_group(n, Some(tag), group_by))
                    .collect();
                (Some(tag.clone()), numbered(&members))
            })
            .collect())
    }

    /// Takes `tag` out of the Group by of every Filter that has it, with its
    /// places. Safe to repeat.
    pub(super) fn remove_from_group_bys(&self, tag: &str) -> io::Result<()> {
        for s in self.stored_filters()? {
            if s.filter.group_by.iter().any(|t| t == tag) {
                self.edit_file(&s.filter.id, |file| {
                    let mut group_by = group_by_of(file);
                    group_by.retain(|t| t != tag);
                    write_group_by(file, &group_by);
                    drop_groups_outside(file, &group_by);
                    Ok(())
                })?;
            }
        }
        Ok(())
    }

    /// Puts `new` in place of `old` in every Filter's Query and Group by,
    /// moving the places of `old`'s Group to `new`'s (those of Tasks only in
    /// `old`'s Group are appended). A Filter naming neither isn't written.
    /// Safe to repeat. Doesn't touch the Tags: reading the Filters here would
    /// bring `old` back.
    pub(super) fn rename_in_filters(&self, old: &str, new: &str) -> io::Result<()> {
        for s in self.read_filters()? {
            self.edit_file(&s.filter.id, |file| {
                let query = file.scalar("query").unwrap_or_default();
                let query = query::rename_tag(query, old, new);
                file.set_scalar("query", query);
                let group_by = group_by_of(file);
                write_group_by(file, &renamed_group_by(&group_by, old, new));
                let mut places = places_of(file);
                if let Some(mut moved) = places.remove(&Some(old.to_owned())) {
                    let group = places.entry(Some(new.to_owned())).or_default();
                    // The file lists places by Task ID, not by place.
                    moved.sort_by(|a, b| compare_positions(a.1, b.1));
                    let mut end = group.iter().map(|p| p.1).fold(0.0, f64::max);
                    for (task, _) in moved {
                        if group.iter().all(|(t, _)| *t != task) {
                            end += 1.0;
                            group.push((task, end));
                        }
                    }
                }
                set_places(file, &places);
                Ok(())
            })?;
        }
        Ok(())
    }

    fn filters_folder(&self) -> PathBuf {
        let beside = self.root.parent().unwrap_or(std::path::Path::new(""));
        beside.join(Self::FILTERS_FOLDER)
    }

    pub(super) fn filter_path(&self, id: &ItemId) -> PathBuf {
        self.filters_folder().join(format!("{id}.md"))
    }

    fn stored_filter(&self, id: &str) -> io::Result<Stored> {
        (self.stored_filters()?.into_iter())
            .find(|s| s.filter.id == id)
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }

    fn set_position(&self, id: &str, position: f64) -> io::Result<()> {
        self.edit_file(id, |file| {
            file.set_scalar("position", position.to_string());
            Ok(())
        })
    }

    /// Applies `change` to the file of the Filter `id`, drops the places of
    /// Tasks it no longer shows in their Group and of Groups no longer in its
    /// Group by (ADR-0024, ADR-0027) and stamps it `updated`; a change
    /// that leaves the file as it was writes nothing, as for Tasks. `now`
    /// judges what the Query shows. Fails with `NotFound` if there is no such
    /// Filter.
    fn rewrite_filter(
        &self,
        id: &str,
        now: Now,
        change: impl FnOnce(&mut Document),
    ) -> io::Result<()> {
        self.edit_file(id, |file| {
            change(file);
            // Not `shown`: a pending Close keeps its place, to be Reverted.
            let nodes = self.load()?;
            let query = file.scalar("query").unwrap_or_default();
            let shown: HashMap<&str, &Node> =
                (matching(nodes.values().map(Arc::as_ref).collect(), query, now).into_iter())
                    .map(|n| (n.task.id.as_str(), n))
                    .collect();
            let group_by = group_by_of(file);
            drop_groups_outside(file, &group_by);
            let mut places = places_of(file);
            for (group, list) in &mut places {
                list.retain(|(task, _)| {
                    (shown.get(task.as_str()))
                        .is_some_and(|n| is_in_group(n, group.as_deref(), &group_by))
                });
            }
            set_places(file, &places);
            Ok(())
        })
    }

    /// Applies `change` to the file of the Filter `id` and stamps it
    /// `updated`; a change that leaves the file as it was writes nothing.
    fn edit_file(
        &self,
        id: &str,
        change: impl FnOnce(&mut Document) -> io::Result<()>,
    ) -> io::Result<()> {
        let path = self.filter_path(&filter_id(id)?);
        let mut file =
            Document::parse(&self.files.read(&path)?).ok_or(io::ErrorKind::InvalidData)?;
        let before = file.render();
        change(&mut file)?;
        if file.render() == before {
            return Ok(());
        }
        file.set_scalar("updated", iso8601(now_ms()));
        self.files.write(&path, &file.render())
    }

    /// The readable Filter files, in the Filters list's order. Only `<id>.md`
    /// is the Filter `id`. A Group-by Tag missing from the Tags file (a Delete
    /// racing an edit) is added back, grey, as a Task's is (ADR-0023).
    pub(super) fn stored_filters(&self) -> io::Result<Vec<Stored>> {
        let found = self.read_filters()?;
        let tags = found.iter().flat_map(|s| s.filter.group_by.iter().cloned());
        self.tags.remember(tags.collect::<BTreeSet<_>>())?;
        Ok(found)
    }

    /// `stored_filters` without bringing back the Tags missing from the Tags file.
    fn read_filters(&self) -> io::Result<Vec<Stored>> {
        let mut found: Vec<Stored> = (self.files.list(&self.filters_folder())?.iter())
            .filter_map(|f| {
                let text = self.files.read(&self.filters_folder().join(&f.name)).ok()?;
                let stored = stored_of(&Document::parse(&text)?)?;
                (f.name == format!("{}.md", stored.filter.id)).then_some(stored)
            })
            .collect();
        found.sort_by(|a, b| {
            compare_positions(a.position, b.position).then_with(|| a.filter.id.cmp(&b.filter.id))
        });
        Ok(found)
    }
}

/// `id` as a Filter's ID; `NotFound` for one no Filter can have.
fn filter_id(id: &str) -> io::Result<ItemId> {
    ItemId::parse(id).ok_or_else(|| io::ErrorKind::NotFound.into())
}

/// Takes the places of Groups `group_by` no longer has out of `file`.
fn drop_groups_outside(file: &mut Document, group_by: &[String]) {
    let mut places = places_of(file);
    places.retain(|group, _| group.as_ref().is_none_or(|tag| group_by.contains(tag)));
    set_places(file, &places);
}

/// The Open Tasks `query` matches, in the order of `found`, its dates judged
/// by `now`; none if it can't be read.
fn matching<'a>(found: Vec<&'a Node>, query: &str, now: Now) -> Vec<&'a Node> {
    let Ok(query) = Query::parse(query) else {
        return Vec::new();
    };
    (found.into_iter())
        .filter(|n| query.matches(&n.task.tags, n.task.due, now))
        .collect()
}

/// The Open Tasks in the order created, then by Item ID: the base order of
/// every list a Filter shows.
fn by_creation(nodes: &Nodes) -> Vec<&Node> {
    let mut open: Vec<&Node> = nodes.values().map(Arc::as_ref).collect();
    open.sort_by(|a, b| (a.created.cmp(&b.created)).then_with(|| a.task.id.cmp(&b.task.id)));
    open
}

/// Every Open Task in the Manual order of a Filter without places: the order
/// created, Subtasks in their Subtask order, see `ordered`.
pub(super) fn all_in_order(nodes: &Nodes) -> Vec<&Node> {
    in_subtask_order(by_creation(nodes))
}

/// `found` (in the order created) in the Filter's order: by `places`, then by
/// `created`, then by Item ID (see `in_filter_order`); then by `sort`, Tasks of
/// one key keeping that order; then the rows of each Parent's Subtasks are
/// refilled in their Subtask order (`in_subtask_order`). `now` judges the
/// days of Due dates.
fn ordered<'a>(
    found: Vec<&'a Node>,
    places: &[(String, f64)],
    sort: FilterSort,
    now: Now,
) -> Vec<&'a Node> {
    let mut found = in_filter_order(found, places);
    found.sort_by_key(|n| sort.rank(&n.task, now)); // stable
    in_subtask_order(found)
}

/// Whether `node` belongs to the Group `group` of a Filter Grouped by
/// `group_by`: it carries the Tag, or (none) carries none of them.
fn is_in_group(node: &Node, group: Option<&str>, group_by: &[String]) -> bool {
    let carries = |tag: &str| node.task.tags.iter().any(|t| t == tag);
    match group {
        Some(tag) => carries(tag),
        None => !group_by.iter().any(|tag| carries(tag)),
    }
}

/// The Groups of a Filter in display order, each with the Tasks it shows in
/// that Group's own order: first the Group without a Tag, then one per
/// Group-by Tag.
fn shown_groups<'a>(
    nodes: &'a Nodes,
    filter: &Stored,
    now: Now,
) -> Vec<(Option<String>, Vec<&'a Node>)> {
    let Filter {
        query,
        sort,
        group_by,
        ..
    } = &filter.filter;
    let found = matching(by_creation(nodes), query, now);
    let tags = group_by.iter().cloned().map(Some);
    (iter::once(None).chain(tags))
        .map(|group| {
            let members = (found.iter().copied())
                .filter(|n| is_in_group(n, group.as_deref(), group_by))
                .collect();
            let places = filter.places.get(&group).map_or(&[][..], Vec::as_slice);
            (group, ordered(members, places, *sort, now))
        })
        .collect()
}

/// Places 1, 2, 3 ... for `list`, in its order.
fn numbered(list: &[&Node]) -> Vec<(String, f64)> {
    (list.iter().zip(1..))
        .map(|(n, place)| (n.task.id.clone(), f64::from(place)))
        .collect()
}

/// The Tasks of `shown` with the key of rank `own`, and where a Task of that
/// key dropped at `to` among all of `shown` falls among them.
fn among_own_key<'a>(
    shown: &[&'a Node],
    to: usize,
    own: Rank,
    rank: impl Fn(&Node) -> Rank,
) -> (Vec<&'a Node>, usize) {
    let at = shown[..to].iter().filter(|n| rank(n) == own).count();
    let group = shown.iter().copied().filter(|n| rank(n) == own);
    (group.collect(), at)
}

/// `places` with the Task `task` put at index `at` of `list` (without it):
/// usually only it changes, see `place_among`.
fn placed_at(
    places: &[(String, f64)],
    list: &[&Node],
    at: usize,
    task: &str,
) -> Vec<(String, f64)> {
    let mut places: HashMap<&str, f64> = places.iter().map(|(id, p)| (id.as_str(), *p)).collect();
    let keys: Vec<Option<f64>> = (list.iter())
        .map(|n| places.get(n.task.id.as_str()).copied())
        .collect();
    let placement = place_among(&keys, at);
    for (at, key) in placement.shifted {
        places.insert(list[at].task.id.as_str(), key);
    }
    places.insert(task, placement.position);
    places
        .into_iter()
        .map(|(id, p)| (id.to_owned(), p))
        .collect()
}

/// `found` as a Filter shows it: the Tasks with a place first, by place, then
/// the rest; equal places and the rest keep the order of `found`.
pub(super) fn in_filter_order<'a>(found: Vec<&'a Node>, places: &[(String, f64)]) -> Vec<&'a Node> {
    let places: HashMap<&str, f64> = places.iter().map(|(id, p)| (id.as_str(), *p)).collect();
    let (mut placed, unplaced): (Vec<&Node>, Vec<&Node>) =
        (found.into_iter()).partition(|n| places.contains_key(n.task.id.as_str()));
    placed
        .sort_by(|a, b| compare_positions(places[a.task.id.as_str()], places[b.task.id.as_str()]));
    placed.extend(unplaced);
    placed
}

/// The `places` entries, `<task-id> <position>` for the Tasks without a Group
/// and `<tag> <task-id> <position>` for a Group; unreadable ones are skipped.
fn places_of(file: &Document) -> Places {
    let mut places = Places::new();
    for entry in file.list("places").unwrap_or_default() {
        let fields: Vec<&str> = entry.split_whitespace().collect();
        let (group, task, position) = match fields[..] {
            [task, position] => (None, task, position),
            [tag, task, position] => (Some(tag.to_owned()), task, position),
            _ => continue,
        };
        if let Ok(position) = position.parse() {
            places
                .entry(group)
                .or_default()
                .push((task.to_owned(), position));
        }
    }
    places
}

/// Writes `places`, sorted so equal orders give equal files; none, no key.
pub(super) fn set_places(file: &mut Document, places: &Places) {
    let mut entries: Vec<String> = (places.iter())
        .flat_map(|(group, list)| {
            let prefix = group
                .as_ref()
                .map_or(String::new(), |tag| format!("{tag} "));
            list.iter().map(move |(id, p)| format!("{prefix}{id} {p}"))
        })
        .collect();
    entries.sort();
    if entries.is_empty() {
        file.remove("places");
    } else {
        file.set("places", Value::List(entries));
    }
}

/// The Tags a Filter file Groups by, in order.
fn group_by_of(file: &Document) -> Vec<String> {
    let text = file.scalar("group-by").unwrap_or_default();
    text.split_whitespace().map(str::to_owned).collect()
}

/// `group_by` with `new` for `old`; if `new` is in it already (a merge), it
/// stays where it was and `old` goes.
fn renamed_group_by(group_by: &[String], old: &str, new: &str) -> Vec<String> {
    if group_by.iter().any(|t| t == new) {
        group_by.iter().filter(|t| *t != old).cloned().collect()
    } else {
        tag::rename_in(group_by, old, new)
    }
}

/// Writes `group_by` as one scalar of Tags separated by spaces; none, no key.
fn write_group_by(file: &mut Document, group_by: &[String]) {
    if group_by.is_empty() {
        file.remove("group-by");
    } else {
        file.set_scalar("group-by", group_by.join(" "));
    }
}

/// The Title, one line and not empty, and the Query, which must parse.
fn checked(title: &str, query: &str) -> Result<String, Error> {
    let title = super::one_line(title);
    if title.is_empty() {
        return Err(Error::EmptyFilterTitle);
    }
    Query::parse(query).map_err(Error::InvalidQuery)?;
    Ok(title)
}

/// `filter` with its match count and Query error, over the `open` Tasks.
fn described(mut filter: Filter, open: &[&Node], now: Now) -> Filter {
    match Query::parse(&filter.query) {
        Ok(query) => {
            let matching = (open.iter()).filter(|n| query.matches(&n.task.tags, n.task.due, now));
            filter.matches = u32::try_from(matching.count()).unwrap_or(u32::MAX);
        }
        Err(e) => filter.error = Some(e.to_string()),
    }
    filter
}

/// Whether `file` is a Filter: it has an id, Title and Query.
pub(crate) fn is_filter(file: &Document) -> bool {
    stored_of(file).is_some()
}

/// The Filter a file describes; `None` for one without an id, Title or Query.
fn stored_of(file: &Document) -> Option<Stored> {
    Some(Stored {
        filter: Filter {
            id: file.scalar("id")?.to_owned(),
            title: file.scalar("title")?.to_owned(),
            query: file.scalar("query")?.to_owned(),
            sort: FilterSort::read(file.scalar("sort")),
            group_by: group_by_of(file),
            matches: 0,
            error: None,
        },
        position: file
            .scalar("position")
            .and_then(|p| p.parse().ok())
            .unwrap_or(0.0),
        places: places_of(file),
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::Scratch;
    use super::*;
    use crate::due::{Due, NOW};
    use crate::{Files, MemoryFiles, Row};
    use std::path::Path;
    use std::sync::Arc;

    fn open() -> (Arc<MemoryFiles>, Tasks) {
        let files = Arc::new(MemoryFiles::default());
        let tasks = Tasks::open_in(files.clone(), "Tasks");
        (files, tasks)
    }

    fn add(tasks: &Tasks, title: &str, tags: &[&str]) -> String {
        let tags: Vec<String> = tags.iter().map(|t| (*t).to_owned()).collect();
        tasks.add(title, 4, &tags, None).unwrap().id
    }

    #[test]
    fn the_tag_being_typed_is_suggested_and_a_group_by_leaves_out_the_listed_ones() {
        let scratch = Scratch::new();
        let tasks = scratch.store();
        let tags = ["wine".to_owned(), "work".to_owned()];
        tasks.add("t", 4, &tags, None).unwrap();
        assert_eq!(
            tasks.suggest_query_tags("@work & !@w").unwrap(),
            ["wine", "work"]
        );
        assert!(tasks.suggest_query_tags("@work ").unwrap().is_empty());
        assert_eq!(tasks.suggest_group_by_tags("@work @w").unwrap(), ["wine"]);
        assert_eq!(tasks.suggest_group_by_tags("@w").unwrap(), tags);
        assert!(tasks.suggest_group_by_tags("@work ").unwrap().is_empty());
    }

    #[test]
    fn filter_titles_come_in_list_order_without_counting() {
        let (_, tasks) = open();
        let work = tasks.create_filter("Work", "@work", "", NOW).unwrap();
        let home = tasks.create_filter("Home", "@home", "", NOW).unwrap();
        assert_eq!(
            tasks.filter_titles().unwrap(),
            [(work.id, "Work".to_owned()), (home.id, "Home".to_owned())]
        );
    }

    fn titles(rows: Vec<Row>) -> Vec<String> {
        rows.into_iter().map(|r| r.task.title).collect()
    }

    /// The rows of the Filter's only Group, which has no Tag.
    fn rows_of_filter(tasks: &Tasks, id: &str) -> Vec<Row> {
        let mut groups = tasks.filter_groups(id, NOW).unwrap();
        assert_eq!(groups.len(), 1);
        let group = groups.remove(0);
        assert_eq!(group.tag, None);
        group.rows
    }

    #[test]
    fn a_new_filter_goes_at_the_end_of_the_list() {
        let (_, tasks) = open();
        assert!(tasks.filters(NOW).unwrap().is_empty());
        let work = tasks
            .create_filter("Work", "@work & !@in-review", "", NOW)
            .unwrap();
        tasks.create_filter("  Home\n", "@home", "", NOW).unwrap();
        let listed = tasks.filters(NOW).unwrap();
        assert_eq!(listed[0], work);
        assert_eq!(
            listed.iter().map(|f| f.title.as_str()).collect::<Vec<_>>(),
            ["Work", "Home"]
        );
        assert_eq!(listed[0].query, "@work & !@in-review");
    }

    #[test]
    fn a_filter_is_a_file_beside_the_tasks() {
        let (files, tasks) = open();
        let filter = tasks.create_filter("Work", "@work | @a", "", NOW).unwrap();
        let text = files
            .read(Path::new(&format!("Filters/{}.md", filter.id)))
            .unwrap();
        let file = Document::parse(&text).unwrap();
        assert_eq!(file.scalar("id"), Some(filter.id.as_str()));
        assert_eq!(file.scalar("title"), Some("Work"));
        assert_eq!(file.scalar("query"), Some("@work | @a"));
        assert_eq!(file.scalar("favorite"), None);
        assert_eq!(file.scalar("position"), Some("1"));
        assert!(file.scalar("updated").is_some());
    }

    #[test]
    fn an_empty_title_or_an_unparsable_query_is_refused_and_saves_nothing() {
        let (files, tasks) = open();
        assert!(matches!(
            tasks.create_filter(" \n ", "@a", "", NOW),
            Err(Error::EmptyFilterTitle)
        ));
        let Err(Error::InvalidQuery(e)) = tasks.create_filter("Work", "@a &", "", NOW) else {
            panic!("expected InvalidQuery");
        };
        assert_eq!(e.position, 4);
        assert!(files.list(Path::new("Filters")).unwrap().is_empty());
    }

    #[test]
    fn checking_a_query_names_its_unknown_tags_or_its_error_and_saves_nothing() {
        let (files, tasks) = open();
        add(&tasks, "t", &["work"]);
        assert_eq!(
            tasks.check_query("@work & !@nope | @x"),
            Ok(vec!["nope".into(), "x".into()])
        );
        assert_eq!(tasks.check_query("@work"), Ok(vec![]));
        assert_eq!(tasks.check_query("@wo* | @*nope"), Ok(vec!["*nope".into()]));
        assert_eq!(tasks.check_query("@work &").unwrap_err().position, 7);
        assert!(files.list(Path::new("Filters")).unwrap().is_empty());
    }

    #[test]
    fn deleting_a_tag_leaves_every_filters_query_as_it_is() {
        let (_, tasks) = open();
        add(&tasks, "t", &["x"]);
        tasks.create_filter("F", "!@x & @y", "", NOW).unwrap();
        tasks.delete_tag("x").unwrap();
        let filter = &tasks.filters(NOW).unwrap()[0];
        assert_eq!(filter.query, "!@x & @y");
        assert_eq!(
            tasks.check_query(&filter.query),
            Ok(vec!["x".into(), "y".into()])
        );
    }

    #[test]
    fn a_file_with_the_retired_favorite_field_reads_and_keeps_it() {
        let (files, tasks) = open();
        let a = tasks.create_filter("A", "@a", "", NOW).unwrap();
        let path = format!("Filters/{}.md", a.id);
        let text = files.read(Path::new(&path)).unwrap();
        files
            .write(
                Path::new(&path),
                &text.replace("position:", "favorite: true\nposition:"),
            )
            .unwrap();
        assert_eq!(names(&tasks), ["A"]);
        tasks.edit_filter(&a.id, "A2", "@a", "", NOW).unwrap();
        let file = Document::parse(&files.read(Path::new(&path)).unwrap()).unwrap();
        assert_eq!(file.scalar("favorite"), Some("true"));
    }

    #[test]
    fn two_filters_may_share_a_title() {
        let (_, tasks) = open();
        tasks.create_filter("Same", "@a", "", NOW).unwrap();
        tasks.create_filter("Same", "@b", "", NOW).unwrap();
        assert_eq!(tasks.filters(NOW).unwrap().len(), 2);
    }

    #[test]
    fn a_filter_shows_the_open_tasks_its_query_matches_the_backlog_included() {
        let (_, tasks) = open();
        add(&tasks, "one", &["work"]);
        add(&tasks, "skipped", &["home"]);
        add(&tasks, "two", &["work", "x"]);
        add(&tasks, "reviewing", &["work", "in-review"]);
        add(&tasks, "later", &["work", "backlog"]);
        let filter = tasks
            .create_filter("Work", "@work & !@in-review", "", NOW)
            .unwrap();
        assert_eq!(
            titles(rows_of_filter(&tasks, &filter.id)),
            ["one", "two", "later"]
        );
    }

    #[test]
    fn tasks_are_matched_on_their_own_tags_blocked_and_subtasks_included() {
        let (_, tasks) = open();
        let parent = add(&tasks, "parent", &["work"]);
        let blocker = add(&tasks, "blocker", &[]);
        let blocked = add(&tasks, "blocked", &["work"]);
        tasks.set_blocked_by(&blocked, &[blocker]).unwrap();
        tasks
            .add_subtask(&parent, "sub", 4, &["work".to_owned()], None)
            .unwrap();
        let untagged = tasks
            .add_subtask(&parent, "untagged sub", 4, &[], None)
            .unwrap();
        tasks.remove_tag(&untagged.id, "work").unwrap();
        let filter = tasks.create_filter("Work", "@work", "", NOW).unwrap();
        let rows = rows_of_filter(&tasks, &filter.id);
        assert_eq!(
            rows.iter()
                .map(|r| r.task.title.as_str())
                .collect::<Vec<_>>(),
            ["parent", "blocked", "sub"]
        );
        assert_eq!(rows[2].parent_title.as_deref(), Some("parent"));
        assert!(rows[1].task.blocked);
    }

    #[test]
    fn quick_add_starts_with_the_tags_of_the_filters_and_chain() {
        let (_, tasks) = open();
        let tags_in = |id: &str| tasks.new_quick_add(Some(id)).unwrap().tags();
        let work = tasks
            .create_filter("F", "@work & !@review & @a", "", NOW)
            .unwrap();
        assert_eq!(tags_in(&work.id), ["work", "a"]);
        for query in ["@a | @b", "@*x", "*"] {
            let filter = tasks.create_filter("F", query, "", NOW).unwrap();
            assert!(tags_in(&filter.id).is_empty());
        }
        assert!(tags_in("aaaaaaaaaaaa").is_empty()); // gone
        assert_eq!(tasks.new_quick_add(None).unwrap().text(), "");
        let typed = tasks.new_quick_add(Some(&work.id)).unwrap();
        assert_eq!((typed.text().as_str(), typed.cursor()), ("@work @a ", 9));
    }

    #[test]
    fn a_task_is_shown_in_the_preferred_filter_or_the_first_that_does() {
        let (_, tasks) = open();
        let id = add(&tasks, "t", &["a", "b"]);
        let stray = add(&tasks, "stray", &[]);
        let filter = |query| tasks.create_filter("F", query, "", NOW).unwrap().id;
        let (other, a, b) = (filter("@other"), filter("@a"), filter("@b"));
        let showing = |task: &str, preferred: Option<&str>| {
            tasks.filter_showing(task, preferred, NOW).unwrap()
        };
        assert_eq!(showing(&id, None), Some(a.clone()));
        assert_eq!(showing(&id, Some(&b)), Some(b));
        assert_eq!(showing(&id, Some(&other)), Some(a));
        assert_eq!(showing(&stray, None), None);
        assert_eq!(showing("aaaaaaaaaaaa", None), None);
    }

    #[test]
    fn a_star_filter_shows_tasks_with_and_without_tags() {
        let (_, tasks) = open();
        add(&tasks, "Plain", &[]);
        add(&tasks, "Tagged", &["a"]);
        let filter = tasks.create_filter("All", "*", "", NOW).unwrap();
        assert_eq!(
            titles(rows_of_filter(&tasks, &filter.id)),
            ["Plain", "Tagged"]
        );
    }

    #[test]
    fn a_task_leaves_the_filter_when_it_no_longer_matches() {
        let (_, tasks) = open();
        let id = add(&tasks, "t", &["work"]);
        let filter = tasks.create_filter("Work", "@work", "", NOW).unwrap();
        assert_eq!(titles(rows_of_filter(&tasks, &filter.id)), ["t"]);
        tasks.remove_tag(&id, "work").unwrap();
        assert!(rows_of_filter(&tasks, &filter.id).is_empty());
        tasks.add_tag(&id, "work").unwrap();
        tasks.add_tag(&id, "backlog").unwrap();
        assert_eq!(titles(rows_of_filter(&tasks, &filter.id)), ["t"]);
        tasks.add_tag(&id, "x").unwrap();
        tasks.remove_tag(&id, "work").unwrap();
        assert!(rows_of_filter(&tasks, &filter.id).is_empty());
    }

    #[test]
    fn an_unreadable_query_matches_nothing_and_an_unknown_filter_is_not_found() {
        let (files, tasks) = open();
        add(&tasks, "t", &["work"]);
        let filter = tasks.create_filter("Work", "@work", "", NOW).unwrap();
        let path = format!("Filters/{}.md", filter.id);
        let mut file = Document::parse(&files.read(Path::new(&path)).unwrap()).unwrap();
        file.set_scalar("query", "@work &");
        files.write(Path::new(&path), &file.render()).unwrap();
        assert_eq!(tasks.filters(NOW).unwrap().len(), 1);
        assert!(rows_of_filter(&tasks, &filter.id).is_empty());
        let missing = tasks.filter_groups("aaaaaaaaaaaa", NOW).unwrap_err();
        assert_eq!(missing.kind(), io::ErrorKind::NotFound);
    }

    fn names(tasks: &Tasks) -> Vec<String> {
        tasks
            .filters(NOW)
            .unwrap()
            .into_iter()
            .map(|f| f.title)
            .collect()
    }

    #[test]
    fn editing_changes_title_and_query_and_keeps_the_place() {
        let (_, tasks) = open();
        let a = tasks.create_filter("A", "@a", "", NOW).unwrap();
        tasks.create_filter("B", "@b", "", NOW).unwrap();
        let edited = tasks
            .edit_filter(&a.id, " New\n", "@x | @y", "", NOW)
            .unwrap();
        assert_eq!(
            (edited.title.as_str(), edited.query.as_str()),
            ("New", "@x | @y")
        );
        assert_eq!(names(&tasks), ["New", "B"]);
    }

    #[test]
    fn editing_refuses_what_creating_refuses_and_saves_nothing() {
        let (_, tasks) = open();
        let a = tasks.create_filter("A", "@a", "", NOW).unwrap();
        assert!(matches!(
            tasks.edit_filter(&a.id, " ", "@a", "", NOW),
            Err(Error::EmptyFilterTitle)
        ));
        assert!(matches!(
            tasks.edit_filter(&a.id, "A", "@a |", "", NOW),
            Err(Error::InvalidQuery(_))
        ));
        assert_eq!(tasks.filters(NOW).unwrap()[0], a);
        assert!(matches!(
            tasks.edit_filter("aaaaaaaaaaaa", "A", "@a", "", NOW),
            Err(Error::Io(e)) if e.kind() == io::ErrorKind::NotFound
        ));
    }

    #[test]
    fn a_filter_moves_before_another_or_to_the_end() {
        let (_, tasks) = open();
        let ids: Vec<String> = ["A", "B", "C", "D"]
            .iter()
            .map(|t| tasks.create_filter(t, "@a", "", NOW).unwrap().id)
            .collect();
        tasks.move_filter(&ids[3], Some(&ids[1])).unwrap();
        assert_eq!(names(&tasks), ["A", "D", "B", "C"]);
        tasks.move_filter(&ids[3], Some(&ids[0])).unwrap();
        assert_eq!(names(&tasks), ["D", "A", "B", "C"]);
        tasks.move_filter(&ids[3], None).unwrap();
        assert_eq!(names(&tasks), ["A", "B", "C", "D"]);
        tasks.move_filter(&ids[0], Some(&ids[0])).unwrap();
        assert_eq!(names(&tasks), ["A", "B", "C", "D"]);
        let unknown = tasks
            .move_filter(&ids[0], Some("aaaaaaaaaaaa"))
            .unwrap_err();
        assert_eq!(unknown.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn a_filter_moves_among_neighbours_that_share_a_position() {
        let (files, tasks) = open();
        let ids: Vec<String> = ["A", "B", "C"]
            .iter()
            .map(|t| tasks.create_filter(t, "@a", "", NOW).unwrap().id)
            .collect();
        for id in &ids {
            let path = format!("Filters/{id}.md");
            let mut file = Document::parse(&files.read(Path::new(&path)).unwrap()).unwrap();
            file.set_scalar("position", "1");
            files.write(Path::new(&path), &file.render()).unwrap();
        }
        let order = names(&tasks);
        let listed = tasks.filters(NOW).unwrap();
        let before = files.read(Path::new(&format!("Filters/{}.md", listed[0].id)));
        tasks
            .move_filter(&listed[2].id, Some(&listed[1].id))
            .unwrap();
        let moved = names(&tasks);
        assert_eq!(moved, [&order[0], &order[2], &order[1]].map(String::clone));
        // The Filter before the drop keeps its file.
        let after = files.read(Path::new(&format!("Filters/{}.md", listed[0].id)));
        assert_eq!(after.unwrap(), before.unwrap());
    }

    #[test]
    fn deleting_a_filter_leaves_every_task_file_untouched() {
        let (files, tasks) = open();
        let id = add(&tasks, "t", &["work"]);
        let before = files.read(Path::new(&format!("Tasks/{id}.md"))).unwrap();
        let a = tasks.create_filter("A", "@work", "", NOW).unwrap();
        let b = tasks.create_filter("B", "@work", "", NOW).unwrap();
        tasks.delete_filter(&a.id).unwrap();
        assert_eq!(tasks.filters(NOW).unwrap(), [b]);
        assert!(!files.exists(Path::new(&format!("Filters/{}.md", a.id))));
        assert_eq!(
            files.read(Path::new(&format!("Tasks/{id}.md"))).unwrap(),
            before
        );
        assert_eq!(
            tasks.delete_filter(&a.id).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
    }

    #[test]
    fn a_filter_counts_the_open_tasks_it_matches() {
        let (_, tasks) = open();
        add(&tasks, "one", &["work"]);
        add(&tasks, "two", &["work"]);
        add(&tasks, "later", &["work", "backlog"]);
        tasks.create_filter("Work", "@work", "", NOW).unwrap();
        tasks.create_filter("None", "@nothing", "", NOW).unwrap();
        let counts: Vec<u32> = tasks
            .filters(NOW)
            .unwrap()
            .iter()
            .map(|f| f.matches)
            .collect();
        assert_eq!(counts, [3, 0]);
    }

    #[test]
    fn a_filter_on_dates_follows_the_day_and_groups_like_any_other() {
        let (_, tasks) = open();
        let due = |text| Due::parse(text);
        let tags =
            |names: &[&str]| -> Vec<String> { names.iter().map(|t| (*t).to_owned()).collect() };
        tasks.add("undated", 4, &tags(&["work"]), None).unwrap();
        tasks
            .add("today", 4, &tags(&["private"]), due("2025-06-03"))
            .unwrap();
        tasks
            .add("late", 4, &tags(&["work"]), due("2025-06-01T09:00+00:00"))
            .unwrap();
        tasks
            .add("tomorrow", 4, &tags(&["work"]), due("2025-06-04"))
            .unwrap();
        tasks.add("parked", 4, &tags(&["backlog"]), None).unwrap();
        let filter = tasks
            .create_filter(
                "Today",
                "(due<=today | !due) & !@backlog",
                "@work @private",
                NOW,
            )
            .unwrap();
        assert_eq!(filter.matches, 3);
        let day_later = Now {
            unix_seconds: NOW.unix_seconds + 86_400,
            ..NOW
        };
        assert_eq!(tasks.filters(day_later).unwrap()[0].matches, 4);
        let groups = tasks.filter_groups(&filter.id, NOW).unwrap();
        let shown: Vec<Vec<String>> = groups.into_iter().map(|g| titles(g.rows)).collect();
        assert_eq!(shown, [vec![], vec!["undated", "late"], vec!["today"]]);
    }

    #[test]
    fn a_filter_with_an_unreadable_query_is_listed_with_its_error_and_can_be_edited() {
        let (files, tasks) = open();
        add(&tasks, "t", &["work"]);
        let filter = tasks.create_filter("Work", "@work", "", NOW).unwrap();
        assert_eq!(filter.error, None);
        let path = format!("Filters/{}.md", filter.id);
        let mut file = Document::parse(&files.read(Path::new(&path)).unwrap()).unwrap();
        file.set_scalar("query", "@work &");
        files.write(Path::new(&path), &file.render()).unwrap();
        let listed = &tasks.filters(NOW).unwrap()[0];
        assert!(listed.error.is_some());
        assert_eq!(listed.matches, 0);
        let fixed = tasks
            .edit_filter(&filter.id, "Work", "@work", "", NOW)
            .unwrap();
        assert_eq!((fixed.error, fixed.matches), (None, 1));
    }

    fn order_fixture() -> (Arc<MemoryFiles>, Tasks, Filter, Vec<String>) {
        let (files, tasks) = open();
        let ids = ["a", "b", "c", "d"]
            .map(|t| add(&tasks, t, &["work"]))
            .to_vec();
        let filter = tasks.create_filter("Work", "@work", "", NOW).unwrap();
        (files, tasks, filter, ids)
    }

    fn shown(tasks: &Tasks, filter: &Filter) -> Vec<String> {
        titles(rows_of_filter(tasks, &filter.id))
    }

    #[test]
    fn a_task_moves_before_another_in_a_filter_or_to_the_end() {
        let (_, tasks, f, ids) = order_fixture();
        tasks
            .move_in_filter(&f.id, None, &ids[3], Some(&ids[1]), NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["a", "d", "b", "c"]);
        tasks
            .move_in_filter(&f.id, None, &ids[3], Some(&ids[0]), NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["d", "a", "b", "c"]);
        tasks
            .move_in_filter(&f.id, None, &ids[3], None, NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["a", "b", "c", "d"]);
        tasks
            .move_in_filter(&f.id, None, &ids[0], Some(&ids[2]), NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["b", "a", "c", "d"]);
        tasks
            .move_in_filter(&f.id, None, &ids[0], Some(&ids[0]), NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["b", "a", "c", "d"]);
    }

    #[test]
    fn moving_an_unknown_task_or_before_one_not_shown_is_not_found() {
        let (_, tasks, f, ids) = order_fixture();
        let other = add(&tasks, "e", &["home"]);
        for (task, before) in [
            ("aaaaaaaaaaaa", None),
            (other.as_str(), None),
            (ids[0].as_str(), Some(other.as_str())),
        ] {
            let e = tasks
                .move_in_filter(&f.id, None, task, before, NOW)
                .unwrap_err();
            assert_eq!(e.kind(), io::ErrorKind::NotFound);
        }
        let e = tasks
            .move_in_filter("aaaaaaaaaaaa", None, &ids[0], None, NOW)
            .unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn the_first_move_places_every_task_shown_in_one_write() {
        let (files, tasks, f, ids) = order_fixture();
        let path = format!("Filters/{}.md", f.id);
        assert_eq!(
            places_of(&Document::parse(&files.read(Path::new(&path)).unwrap()).unwrap()),
            Places::new()
        );
        tasks
            .move_in_filter(&f.id, None, &ids[3], Some(&ids[0]), NOW)
            .unwrap();
        let file = Document::parse(&files.read(Path::new(&path)).unwrap()).unwrap();
        let mut placed: Vec<String> = (places_of(&file).remove(&None).unwrap())
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        placed.sort();
        let mut all = ids.clone();
        all.sort();
        assert_eq!(placed, all);
    }

    #[test]
    fn later_moves_write_the_filter_file_only_and_leave_actives_order() {
        let (files, tasks, f, ids) = order_fixture();
        tasks
            .move_in_filter(&f.id, None, &ids[3], Some(&ids[0]), NOW)
            .unwrap();
        let tasks_before: Vec<String> = ids
            .iter()
            .map(|id| files.read(Path::new(&format!("Tasks/{id}.md"))).unwrap())
            .collect();
        let other = tasks.create_filter("Other", "@work", "", NOW).unwrap();
        tasks
            .move_in_filter(&f.id, None, &ids[1], None, NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["d", "a", "c", "b"]);
        assert_eq!(shown(&tasks, &other), ["a", "b", "c", "d"]);
        assert_eq!(titles(tasks.rows().unwrap()), ["a", "b", "c", "d"]);
        let tasks_after: Vec<String> = ids
            .iter()
            .map(|id| files.read(Path::new(&format!("Tasks/{id}.md"))).unwrap())
            .collect();
        assert_eq!(tasks_before, tasks_after);
    }

    #[test]
    fn tasks_without_a_place_follow_the_placed_ones_in_the_order_created() {
        let (_, tasks, f, ids) = order_fixture();
        tasks
            .move_in_filter(&f.id, None, &ids[2], Some(&ids[0]), NOW)
            .unwrap();
        add(&tasks, "e", &["work"]);
        add(&tasks, "f", &["work"]);
        assert_eq!(shown(&tasks, &f), ["c", "a", "b", "d", "e", "f"]);
    }

    #[test]
    fn unplaced_tasks_follow_the_placed_ones_by_created_then_item_id() {
        let (files, tasks) = open();
        let f = tasks.create_filter("F", "*", "", NOW).unwrap();
        // `x` and `y` tie.
        for (id, created) in [
            ("aaaaaaaaaaaa", "2024-03-01T00:00:00Z"),
            ("bbbbbbbbbbbb", "2024-01-01T00:00:00Z"),
            ("yyyyyyyyyyyy", "2024-02-01T00:00:00Z"),
            ("xxxxxxxxxxxx", "2024-02-01T00:00:00Z"),
        ] {
            files.load(
                Path::new(&format!("Tasks/{id}.md")),
                format!("---\nid: {id}\ntitle: {id}\npriority: 4\ncreated: {created}\nupdated: 2024-04-01T00:00:00Z\n---\n"),
            );
        }
        assert_eq!(
            shown(&tasks, &f),
            [
                "bbbbbbbbbbbb",
                "xxxxxxxxxxxx",
                "yyyyyyyyyyyy",
                "aaaaaaaaaaaa"
            ]
        );
        tasks
            .move_in_filter(&f.id, None, "aaaaaaaaaaaa", Some("bbbbbbbbbbbb"), NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f)[0], "aaaaaaaaaaaa");
    }

    #[test]
    fn places_of_tasks_no_longer_shown_are_dropped_so_a_returning_task_starts_at_the_end() {
        let (files, tasks, f, ids) = order_fixture();
        tasks
            .move_in_filter(&f.id, None, &ids[3], Some(&ids[0]), NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["d", "a", "b", "c"]);
        tasks.remove_tag(&ids[3], "work").unwrap();
        // Any write of the Filter's file drops the place.
        tasks.edit_filter(&f.id, "Work", "@work", "", NOW).unwrap();
        let text = files
            .read(Path::new(&format!("Filters/{}.md", f.id)))
            .unwrap();
        assert!(!text.contains(&ids[3]));
        tasks.add_tag(&ids[3], "work").unwrap();
        assert_eq!(shown(&tasks, &f), ["a", "b", "c", "d"]);
    }

    #[test]
    fn a_drop_where_the_task_already_is_writes_nothing() {
        let (files, tasks, f, ids) = order_fixture();
        let path = format!("Filters/{}.md", f.id);
        let before = files.read(Path::new(&path)).unwrap();
        tasks
            .move_in_filter(&f.id, None, &ids[1], Some(&ids[2]), NOW)
            .unwrap();
        tasks
            .move_in_filter(&f.id, None, &ids[3], None, NOW)
            .unwrap();
        assert_eq!(files.read(Path::new(&path)).unwrap(), before);
    }

    #[test]
    fn a_pending_close_keeps_its_place_to_be_reverted() {
        let (_, tasks, f, ids) = order_fixture();
        tasks
            .move_in_filter(&f.id, None, &ids[3], Some(&ids[0]), NOW)
            .unwrap();
        tasks.close(&ids[3]).unwrap();
        assert_eq!(shown(&tasks, &f), ["a", "b", "c"]);
        tasks
            .edit_filter(&f.id, "Renamed", "@work", "", NOW)
            .unwrap();
        tasks.revert();
        assert_eq!(shown(&tasks, &f), ["d", "a", "b", "c"]);
    }

    #[test]
    fn places_that_share_a_key_leave_room_on_a_move() {
        let (files, tasks, f, ids) = order_fixture();
        let path = format!("Filters/{}.md", f.id);
        let mut file = Document::parse(&files.read(Path::new(&path)).unwrap()).unwrap();
        let tied: Vec<String> = ids.iter().map(|id| format!("{id} 1")).collect();
        file.set("places", Value::List(tied));
        files.write(Path::new(&path), &file.render()).unwrap();
        assert_eq!(shown(&tasks, &f), ["a", "b", "c", "d"]);
        tasks
            .move_in_filter(&f.id, None, &ids[3], Some(&ids[2]), NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["a", "b", "d", "c"]);
    }

    /// Tasks "p", "s1", "s2", "s3" (the Subtasks of p), "t1", "t2", "t3" in
    /// this order, all tagged `work`, and a Filter `@work`.
    fn subtask_fixture() -> (Arc<MemoryFiles>, Tasks, Filter, Vec<String>) {
        let (files, tasks) = open();
        let p = add(&tasks, "p", &["work"]);
        let mut ids = vec![p.clone()];
        for title in ["s1", "s2", "s3"] {
            let id = tasks.add_subtask(&p, title, 4, &[], None).unwrap().id;
            ids.push(id);
        }
        for title in ["t1", "t2", "t3"] {
            ids.push(add(&tasks, title, &["work"]));
        }
        let filter = tasks.create_filter("Work", "@work", "", NOW).unwrap();
        (files, tasks, filter, ids)
    }

    fn sheet(tasks: &Tasks, parent: &str) -> Vec<String> {
        titles(tasks.subtasks(parent).unwrap())
    }

    #[test]
    fn a_task_dropped_on_another_follows_its_new_parent_and_its_subtasks() {
        let (_, tasks, f, ids) = subtask_fixture();
        let nested = tasks.add_subtask(&ids[3], "n", 4, &[], None).unwrap().id;
        tasks
            .move_in_filter(&f.id, None, &nested, Some(&ids[4]), NOW)
            .unwrap();
        // Below the last row of p's Subtasks at any depth.
        tasks
            .make_subtask_in_filter(&f.id, None, &ids[6], &ids[0], NOW)
            .unwrap();
        assert_eq!(
            shown(&tasks, &f),
            ["p", "s1", "s2", "s3", "n", "t3", "t1", "t2"]
        );
        assert_eq!(sheet(&tasks, &ids[0]), ["s1", "s2", "s3", "t3"]);
    }

    #[test]
    fn a_task_dropped_on_one_below_it_moves_down_to_it() {
        let (_, tasks, f, ids) = subtask_fixture();
        tasks
            .make_subtask_in_filter(&f.id, None, &ids[4], &ids[5], NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["p", "s1", "s2", "s3", "t2", "t1", "t3"]);
        assert_eq!(sheet(&tasks, &ids[5]), ["t1"]);
    }

    #[test]
    fn a_task_dropped_on_another_in_a_sorted_filter_keeps_the_sort() {
        let (files, tasks, f, ids) = subtask_fixture();
        let sorted = FilterSort::Priority(Direction::Ascending);
        tasks.set_sort(&f.id, sorted, NOW).unwrap();
        let filter_file = || {
            files
                .read(Path::new(&format!("Filters/{}.md", f.id)))
                .unwrap()
        };
        let before = filter_file();
        tasks
            .make_subtask_in_filter(&f.id, None, &ids[4], &ids[6], NOW)
            .unwrap();
        assert_eq!(filter_file(), before);
        assert_eq!(sheet(&tasks, &ids[6]), ["t1"]);
    }

    #[test]
    fn a_refused_drop_on_another_task_changes_nothing() {
        let (files, tasks, f, ids) = subtask_fixture();
        let read = |path: String| files.read(Path::new(&path)).ok();
        let snapshot = || {
            (ids.iter().map(|id| read(format!("Tasks/{id}.md"))))
                .chain([read(format!("Filters/{}.md", f.id))])
                .collect::<Vec<_>>()
        };
        let before = snapshot();
        assert!(matches!(
            tasks.make_subtask_in_filter(&f.id, None, &ids[0], &ids[1], NOW),
            Err(Error::SubtaskOfItself)
        ));
        assert!(
            tasks
                .make_subtask_in_filter("zzzzzzzzzzzz", None, &ids[4], &ids[0], NOW)
                .is_err()
        );
        assert_eq!(snapshot(), before);
    }

    #[test]
    fn siblings_take_the_rows_the_filter_gives_them_in_subtask_order() {
        let (_, tasks, f, ids) = subtask_fixture();
        tasks
            .move_in_filter(&f.id, None, &ids[4], Some(&ids[2]), NOW)
            .unwrap();
        tasks
            .move_in_filter(&f.id, None, &ids[5], Some(&ids[3]), NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["p", "s1", "t1", "s2", "t2", "s3", "t3"]);
        // The sheet reorders the Subtasks; the Filter keeps its rows for them.
        tasks.move_subtask(&ids[3], Some(&ids[1])).unwrap();
        assert_eq!(sheet(&tasks, &ids[0]), ["s3", "s1", "s2"]);
        assert_eq!(shown(&tasks, &f), ["p", "s3", "t1", "s1", "t2", "s2", "t3"]);
    }

    #[test]
    fn a_drag_in_a_filter_passing_a_sibling_changes_the_subtask_order_everywhere() {
        let (_, tasks, f, ids) = subtask_fixture();
        let other = tasks.create_filter("Other", "@work", "", NOW).unwrap();
        // s3 passes s2: just after the last sibling it now follows.
        tasks
            .move_in_filter(&f.id, None, &ids[3], Some(&ids[2]), NOW)
            .unwrap();
        assert_eq!(sheet(&tasks, &ids[0]), ["s1", "s3", "s2"]);
        assert_eq!(shown(&tasks, &other)[..4], ["p", "s1", "s3", "s2"]);
        // To the front: before the first sibling it now precedes.
        tasks
            .move_in_filter(&f.id, None, &ids[3], Some(&ids[1]), NOW)
            .unwrap();
        assert_eq!(sheet(&tasks, &ids[0]), ["s3", "s1", "s2"]);
        // To the end.
        tasks
            .move_in_filter(&f.id, None, &ids[3], None, NOW)
            .unwrap();
        assert_eq!(sheet(&tasks, &ids[0]), ["s1", "s2", "s3"]);
        assert_eq!(shown(&tasks, &f)[6], "s3");
    }

    #[test]
    fn a_drag_passing_no_sibling_changes_only_that_filters_order() {
        let (files, tasks, f, ids) = subtask_fixture();
        let other = tasks.create_filter("Other", "@work", "", NOW).unwrap();
        tasks
            .move_in_filter(&f.id, None, &ids[4], Some(&ids[2]), NOW)
            .unwrap();
        let task = |id: &str| files.read(Path::new(&format!("Tasks/{id}.md"))).unwrap();
        let before: Vec<_> = ids.iter().map(|id| task(id)).collect();
        tasks
            .move_in_filter(&f.id, None, &ids[2], Some(&ids[4]), NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f)[..4], ["p", "s1", "s2", "t1"]);
        assert_eq!(sheet(&tasks, &ids[0]), ["s1", "s2", "s3"]);
        assert_eq!(ids.iter().map(|id| task(id)).collect::<Vec<_>>(), before);
        assert_eq!(shown(&tasks, &other)[..4], ["p", "s1", "s2", "s3"]);
    }

    #[test]
    fn a_drag_passing_a_sibling_hidden_from_the_filter_follows_the_shown_ones() {
        let (_, tasks, _, ids) = subtask_fixture();
        tasks.add_tag(&ids[1], "x").unwrap();
        tasks.add_tag(&ids[3], "x").unwrap();
        let f = tasks.create_filter("X", "@x", "", NOW).unwrap();
        tasks
            .move_in_filter(&f.id, None, &ids[3], Some(&ids[1]), NOW)
            .unwrap();
        assert_eq!(sheet(&tasks, &ids[0]), ["s3", "s1", "s2"]);
    }

    /// "a" P3, "b" P1, "c" P3, "d" P2, "e" P1 in this Manual order, in a
    /// Filter `@work`.
    fn priority_fixture() -> (Arc<MemoryFiles>, Tasks, Filter, Vec<String>) {
        let (files, tasks) = open();
        let ids = [("a", 3), ("b", 1), ("c", 3), ("d", 2), ("e", 1)]
            .map(|(title, priority)| {
                let task = tasks.add(title, priority, &["work".into()], None).unwrap();
                task.id
            })
            .to_vec();
        let filter = tasks.create_filter("Work", "@work", "", NOW).unwrap();
        (files, tasks, filter, ids)
    }

    const ASCENDING: FilterSort = FilterSort::Priority(Direction::Ascending);
    const DESCENDING: FilterSort = FilterSort::Priority(Direction::Descending);

    #[test]
    fn both_directions_sort_by_priority_with_ties_in_manual_order() {
        let (_, tasks, f, ids) = priority_fixture();
        tasks.set_sort(&f.id, ASCENDING, NOW).unwrap();
        assert_eq!(shown(&tasks, &f), ["b", "e", "d", "a", "c"]);
        tasks
            .move_in_filter(&f.id, None, &ids[4], Some(&ids[1]), NOW)
            .unwrap(); // e before b
        assert_eq!(shown(&tasks, &f), ["e", "b", "d", "a", "c"]);
        tasks.set_sort(&f.id, DESCENDING, NOW).unwrap();
        assert_eq!(shown(&tasks, &f), ["a", "c", "d", "e", "b"]); // groups flip only
        assert_eq!(tasks.stored_filters().unwrap()[0].filter.sort, DESCENDING);
    }

    #[test]
    fn a_sort_writes_no_task_file() {
        let (files, tasks, f, ids) = priority_fixture();
        let task = |id: &str| files.read(Path::new(&format!("Tasks/{id}.md"))).unwrap();
        let before: Vec<_> = ids.iter().map(|id| task(id)).collect();
        tasks.set_sort(&f.id, ASCENDING, NOW).unwrap();
        tasks
            .move_in_filter(&f.id, None, &ids[2], Some(&ids[0]), NOW)
            .unwrap();
        tasks.set_sort(&f.id, FilterSort::Manual, NOW).unwrap();
        assert_eq!(ids.iter().map(|id| task(id)).collect::<Vec<_>>(), before);
    }

    #[test]
    fn new_newly_matching_and_reprioritised_tasks_take_their_sorted_place() {
        let (_, tasks, f, ids) = priority_fixture();
        tasks.set_sort(&f.id, ASCENDING, NOW).unwrap();
        add_priority(&tasks, "f", 3, &["work"]);
        assert_eq!(shown(&tasks, &f), ["b", "e", "d", "a", "c", "f"]);
        let x = add_priority(&tasks, "x", 1, &[]);
        tasks.add_tag(&x, "work").unwrap();
        assert_eq!(shown(&tasks, &f), ["b", "e", "x", "d", "a", "c", "f"]);
        tasks
            .edit(&ids[2], "c", "", 1, &["work".to_owned()], None)
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["b", "c", "e", "x", "d", "a", "f"]);
    }

    fn add_priority(tasks: &Tasks, title: &str, priority: u8, tags: &[&str]) -> String {
        let tags: Vec<String> = tags.iter().map(|t| (*t).to_owned()).collect();
        tasks.add(title, priority, &tags, None).unwrap().id
    }

    #[test]
    fn a_drag_within_the_priority_group_keeps_the_sort() {
        let (_, tasks, f, ids) = priority_fixture();
        tasks.set_sort(&f.id, ASCENDING, NOW).unwrap();
        tasks
            .move_in_filter(&f.id, None, &ids[2], Some(&ids[0]), NOW)
            .unwrap(); // c before a
        assert_eq!(shown(&tasks, &f), ["b", "e", "d", "c", "a"]);
        tasks
            .move_in_filter(&f.id, None, &ids[2], None, NOW)
            .unwrap(); // the end, still P3
        assert_eq!(shown(&tasks, &f), ["b", "e", "d", "a", "c"]);
        assert_eq!(tasks.stored_filters().unwrap()[0].filter.sort, ASCENDING);
    }

    #[test]
    fn a_drag_across_groups_keeps_the_order_shown_and_turns_manual_in_one_write() {
        let (files, tasks, f, ids) = priority_fixture();
        tasks.set_sort(&f.id, ASCENDING, NOW).unwrap();
        files.take_changes();
        tasks
            .move_in_filter(&f.id, None, &ids[0], Some(&ids[1]), NOW)
            .unwrap(); // a before b
        assert_eq!(files.take_changes().len(), 1);
        assert_eq!(shown(&tasks, &f), ["a", "b", "e", "d", "c"]);
        assert_eq!(
            tasks.stored_filters().unwrap()[0].filter.sort,
            FilterSort::Manual
        );
        tasks.set_sort(&f.id, DESCENDING, NOW).unwrap();
        tasks
            .move_in_filter(&f.id, None, &ids[1], None, NOW)
            .unwrap(); // P1 b to the end
        assert_eq!(shown(&tasks, &f), ["a", "c", "d", "e", "b"]);
        assert_eq!(tasks.stored_filters().unwrap()[0].filter.sort, DESCENDING);
        tasks
            .move_in_filter(&f.id, None, &ids[1], Some(&ids[3]), NOW)
            .unwrap(); // b before d
        assert_eq!(shown(&tasks, &f), ["a", "c", "b", "d", "e"]);
        assert_eq!(
            tasks.stored_filters().unwrap()[0].filter.sort,
            FilterSort::Manual
        );
    }

    #[test]
    fn picking_manual_keeps_the_order_shown_and_picking_priority_clears_it() {
        let (_, tasks, f, ids) = priority_fixture();
        tasks.set_sort(&f.id, ASCENDING, NOW).unwrap();
        tasks.set_sort(&f.id, FilterSort::Manual, NOW).unwrap();
        assert_eq!(shown(&tasks, &f), ["b", "e", "d", "a", "c"]);
        tasks
            .move_in_filter(&f.id, None, &ids[4], Some(&ids[1]), NOW)
            .unwrap(); // e before b
        tasks.set_sort(&f.id, ASCENDING, NOW).unwrap();
        assert_eq!(shown(&tasks, &f), ["b", "e", "d", "a", "c"]); // places gone
        assert!(tasks.stored_filters().unwrap()[0].places.is_empty());
    }

    #[test]
    fn sorted_subtasks_take_their_own_priority_but_siblings_keep_their_subtask_order() {
        let (_, tasks, _, _) = priority_fixture();
        let p = add_priority(&tasks, "p", 4, &["work"]);
        tasks
            .add_subtask(&p, "s1", 3, &["work".into()], None)
            .unwrap();
        tasks
            .add_subtask(&p, "s2", 1, &["work".into()], None)
            .unwrap();
        let f = tasks.create_filter("Work", "@work", "", NOW).unwrap();
        tasks.set_sort(&f.id, ASCENDING, NOW).unwrap();
        // The rows of s1 (P3) and s2 (P1) are refilled in Subtask order.
        assert_eq!(
            shown(&tasks, &f),
            ["b", "e", "s1", "d", "a", "c", "s2", "p"]
        );
    }

    /// "a" 06-05, "b" undated, "c" 06-03T09:00, "d" 06-05T08:00, "e" undated,
    /// "f" 06-03 in this Manual order, in a Filter `@work`.
    fn due_fixture() -> (Tasks, Filter, Vec<String>) {
        let (_, tasks) = open();
        let ids = [
            ("a", Some("2025-06-05")),
            ("b", None),
            ("c", Some("2025-06-03T09:00+00:00")),
            ("d", Some("2025-06-05T08:00+00:00")),
            ("e", None),
            ("f", Some("2025-06-03")),
        ]
        .map(|(title, due)| {
            let due = due.and_then(Due::parse);
            tasks.add(title, 4, &["work".into()], due).unwrap().id
        })
        .to_vec();
        let filter = tasks.create_filter("Work", "@work", "", NOW).unwrap();
        (tasks, filter, ids)
    }

    #[test]
    fn both_directions_sort_by_due_date_with_undated_last_and_ties_in_manual_order() {
        let (tasks, f, ids) = due_fixture();
        let due = |direction| FilterSort::Due(direction);
        tasks
            .set_sort(&f.id, due(Direction::Ascending), NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["c", "f", "a", "d", "b", "e"]);
        tasks
            .move_in_filter(&f.id, None, &ids[5], Some(&ids[2]), NOW)
            .unwrap(); // f before c
        assert_eq!(shown(&tasks, &f), ["f", "c", "a", "d", "b", "e"]);
        tasks
            .set_sort(&f.id, due(Direction::Descending), NOW)
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["a", "d", "f", "c", "b", "e"]);
        assert_eq!(
            tasks.stored_filters().unwrap()[0].filter.sort,
            due(Direction::Descending)
        );
    }

    #[test]
    fn a_due_time_sorts_by_the_day_it_falls_on_in_the_clients_zone() {
        let (_, tasks) = open();
        for (title, due) in [
            ("plain", "2025-06-04"),
            ("late", "2025-06-03T23:30+02:00"), // 06:30 on the 4th in Tokyo
            ("early", "2025-06-03"),
        ] {
            tasks.add(title, 4, &[], Due::parse(due)).unwrap();
        }
        let f = tasks.create_filter("All", "*", "", NOW).unwrap();
        let ascending = FilterSort::Due(Direction::Ascending);
        tasks.set_sort(&f.id, ascending, NOW).unwrap();
        let in_zone = |offset_minutes| {
            let now = Now {
                offset_minutes,
                ..NOW
            };
            let rows = tasks.filter_groups(&f.id, now).unwrap().remove(0).rows;
            titles(rows)
        };
        assert_eq!(in_zone(120), ["late", "early", "plain"]);
        assert_eq!(in_zone(540), ["early", "plain", "late"]);
    }

    #[test]
    fn due_sorted_subtasks_keep_their_subtask_order() {
        let (tasks, f, ids) = due_fixture();
        tasks
            .add_subtask(&ids[1], "s1", 4, &["work".into()], Due::parse("2025-06-09"))
            .unwrap();
        tasks
            .add_subtask(&ids[1], "s2", 4, &["work".into()], Due::parse("2025-06-01"))
            .unwrap();
        tasks
            .set_sort(&f.id, FilterSort::Due(Direction::Ascending), NOW)
            .unwrap();
        // s2 (06-01) sorts first, but the rows of s1 and s2 are refilled in Subtask order.
        assert_eq!(
            shown(&tasks, &f),
            ["s1", "c", "f", "a", "d", "s2", "b", "e"]
        );
    }

    #[test]
    fn the_due_key_is_stored_and_switching_keys_resets_the_direction() {
        let (tasks, f, _) = due_fixture();
        let descending = FilterSort::Due(Direction::Descending);
        tasks.set_sort(&f.id, descending, NOW).unwrap();
        assert_eq!(tasks.stored_filters().unwrap()[0].filter.sort, descending);
        assert_eq!(descending.with_key(FilterSortKey::Due), descending);
        assert_eq!(
            descending.with_key(FilterSortKey::Priority),
            FilterSort::Priority(Direction::Ascending)
        );
    }

    #[test]
    fn an_unknown_sort_reads_as_manual_and_survives_a_write() {
        let (files, tasks, f, ids) = priority_fixture();
        let path = format!("Filters/{}.md", f.id);
        let text = files.read(Path::new(&path)).unwrap();
        files
            .write(
                Path::new(&path),
                &text.replace("position:", "sort: created ascending\nposition:"),
            )
            .unwrap();
        assert_eq!(shown(&tasks, &f), ["a", "b", "c", "d", "e"]);
        tasks
            .move_in_filter(&f.id, None, &ids[4], Some(&ids[0]), NOW)
            .unwrap();
        let file = Document::parse(&files.read(Path::new(&path)).unwrap()).unwrap();
        assert_eq!(file.scalar("sort"), Some("created ascending"));
    }

    #[test]
    fn the_menu_keys_and_their_directions() {
        assert_eq!(
            FilterSortKey::ALL.map(|k| FilterSort::Manual.with_key(k)),
            [
                FilterSort::Manual,
                ASCENDING,
                FilterSort::Due(Direction::Ascending)
            ]
        );
        assert_eq!(DESCENDING.with_key(FilterSortKey::Priority), DESCENDING);
        assert_eq!(
            DESCENDING.with_key(FilterSortKey::Manual).key(),
            FilterSortKey::Manual
        );
    }

    /// The Filter's Groups as (Tag, Titles).
    fn grouped(tasks: &Tasks, id: &str) -> Vec<(Option<String>, Vec<String>)> {
        let groups = tasks.filter_groups(id, NOW).unwrap();
        (groups.into_iter())
            .map(|g| (g.tag, titles(g.rows)))
            .collect()
    }

    fn group(tag: Option<&str>, titles: &[&str]) -> (Option<String>, Vec<String>) {
        (
            tag.map(str::to_owned),
            titles.iter().map(|t| (*t).to_owned()).collect(),
        )
    }

    /// "x" @work, "y" @private, "z" no Tag, "xy" both; in a Filter `*`
    /// Grouped by `@work @private`.
    fn group_fixture() -> (Arc<MemoryFiles>, Tasks, Filter) {
        let (files, tasks) = open();
        add(&tasks, "x", &["work"]);
        add(&tasks, "y", &["private"]);
        add(&tasks, "z", &[]);
        add(&tasks, "xy", &["private", "work"]);
        let f = tasks
            .create_filter("All", "*", "@work @private", NOW)
            .unwrap();
        (files, tasks, f)
    }

    #[test]
    fn groups_follow_the_group_by_order_after_the_tasks_without_a_group() {
        let (_, tasks, f) = group_fixture();
        assert_eq!(
            grouped(&tasks, &f.id),
            [
                group(None, &["z"]),
                group(Some("work"), &["x", "xy"]),
                group(Some("private"), &["y", "xy"]),
            ]
        );
        assert_eq!(f.group_by, ["work", "private"]);
    }

    #[test]
    fn an_empty_group_keeps_its_heading_even_if_the_query_excludes_its_tag() {
        let (_, tasks) = open();
        add(&tasks, "a", &["work"]);
        add(&tasks, "b", &["home"]);
        let f = tasks.create_filter("F", "!@home", "@home", NOW).unwrap();
        assert_eq!(
            grouped(&tasks, &f.id),
            [group(None, &["a"]), group(Some("home"), &[])]
        );
    }

    #[test]
    fn a_subtask_is_grouped_by_its_own_tags_and_keeps_its_subtask_order() {
        let (_, tasks) = open();
        let parent = add(&tasks, "p", &["a"]);
        tasks
            .add_subtask(&parent, "s1", 4, &["b".into()], None)
            .unwrap();
        tasks.add_subtask(&parent, "s2", 4, &[], None).unwrap();
        tasks
            .add_subtask(&parent, "s3", 4, &["b".into()], None)
            .unwrap();
        let f = tasks.create_filter("F", "*", "@b", NOW).unwrap();
        assert_eq!(
            grouped(&tasks, &f.id),
            [group(None, &["p", "s2"]), group(Some("b"), &["s1", "s3"])]
        );
    }

    #[test]
    fn sort_applies_within_each_group() {
        let (_, tasks) = open();
        let tag = vec!["w".to_owned()];
        tasks.add("low", 4, &tag, None).unwrap();
        tasks.add("high", 1, &tag, None).unwrap();
        tasks.add("plain low", 4, &[], None).unwrap();
        tasks.add("plain high", 1, &[], None).unwrap();
        let f = tasks.create_filter("F", "*", "@w", NOW).unwrap();
        tasks.set_sort(&f.id, ASCENDING, NOW).unwrap();
        assert_eq!(
            grouped(&tasks, &f.id),
            [
                group(None, &["plain high", "plain low"]),
                group(Some("w"), &["high", "low"]),
            ]
        );
    }

    #[test]
    fn closing_a_task_removes_it_from_every_group_and_revert_brings_it_back() {
        let (_, tasks, f) = group_fixture();
        let xy = tasks
            .rows()
            .unwrap()
            .into_iter()
            .find(|r| r.task.title == "xy");
        let xy = xy.unwrap().task.id;
        tasks.close(&xy).unwrap();
        assert_eq!(
            grouped(&tasks, &f.id),
            [
                group(None, &["z"]),
                group(Some("work"), &["x"]),
                group(Some("private"), &["y"])
            ]
        );
        tasks.revert();
        assert_eq!(grouped(&tasks, &f.id)[1], group(Some("work"), &["x", "xy"]));
        assert_eq!(
            grouped(&tasks, &f.id)[2],
            group(Some("private"), &["y", "xy"])
        );
    }

    #[test]
    fn group_by_is_a_scalar_of_tags_and_absent_without_one() {
        let (files, tasks, f) = group_fixture();
        let path = format!("Filters/{}.md", f.id);
        let file = Document::parse(&files.read(Path::new(&path)).unwrap()).unwrap();
        assert_eq!(file.scalar("group-by"), Some("work private"));
        tasks.edit_filter(&f.id, "All", "*", "  ", NOW).unwrap();
        let file = Document::parse(&files.read(Path::new(&path)).unwrap()).unwrap();
        assert_eq!(file.scalar("group-by"), None);
        assert_eq!(
            grouped(&tasks, &f.id),
            [group(None, &["x", "y", "z", "xy"])]
        );
    }

    #[test]
    fn group_by_text_drops_repeats_and_at_signs() {
        let (_, tasks, f) = group_fixture();
        let edited = tasks
            .edit_filter(&f.id, "All", "*", "@private work  @private", NOW)
            .unwrap();
        assert_eq!(edited.group_by, ["private", "work"]);
    }

    #[test]
    fn an_unknown_tag_a_wildcard_or_other_text_is_refused_and_saves_nothing() {
        let (files, tasks, f) = group_fixture();
        let path = format!("Filters/{}.md", f.id);
        let before = files.read(Path::new(&path)).unwrap();
        for (text, unknown) in [
            ("@work @nope", true),
            ("@wo*", false),
            ("@Work", false),
            ("@", false),
        ] {
            let refused = tasks.edit_filter(&f.id, "Other", "*", text, NOW);
            match refused {
                Err(Error::UnknownGroupByTag(_)) if unknown => {}
                Err(Error::InvalidGroupByTag(_)) if !unknown => {}
                other => panic!("{text}: {other:?}"),
            }
            assert!(tasks.check_group_by(text).is_err());
        }
        assert!(matches!(
            tasks.create_filter("New", "*", "@nope", NOW),
            Err(Error::UnknownGroupByTag(_))
        ));
        assert_eq!(files.read(Path::new(&path)).unwrap(), before);
        assert_eq!(files.list(Path::new("Filters")).unwrap().len(), 1);
        assert_eq!(
            tasks.check_group_by("@work private").unwrap(),
            ["work", "private"]
        );
    }

    /// The ID of the Task titled `title`.
    fn id_of(tasks: &Tasks, title: &str) -> String {
        let rows = tasks.rows().unwrap();
        rows.into_iter()
            .find(|r| r.task.title == title)
            .unwrap()
            .task
            .id
    }

    fn drag(tasks: &Tasks, f: &Filter, group: Option<&str>, task: &str, before: Option<&str>) {
        let (task, before) = (id_of(tasks, task), before.map(|b| id_of(tasks, b)));
        tasks
            .move_in_filter(&f.id, group, &task, before.as_deref(), NOW)
            .unwrap();
    }

    #[test]
    fn a_drag_in_one_group_leaves_the_same_task_in_its_other_groups() {
        let (files, tasks, f) = group_fixture();
        drag(&tasks, &f, Some("work"), "xy", Some("x"));
        assert_eq!(grouped(&tasks, &f.id)[1], group(Some("work"), &["xy", "x"]));
        assert_eq!(
            grouped(&tasks, &f.id)[2],
            group(Some("private"), &["y", "xy"])
        );
        let text = files
            .read(Path::new(&format!("Filters/{}.md", f.id)))
            .unwrap();
        let file = Document::parse(&text).unwrap();
        let entries = file.list("places").unwrap();
        assert!(
            entries.iter().all(|e| e.starts_with("work ")),
            "{entries:?}"
        );
    }

    #[test]
    fn a_drag_among_the_tasks_without_a_group_orders_them() {
        let (_, tasks) = open();
        add(&tasks, "a", &[]);
        add(&tasks, "b", &[]);
        add(&tasks, "w", &["work"]);
        let f = tasks.create_filter("F", "*", "@work", NOW).unwrap();
        drag(&tasks, &f, None, "b", Some("a"));
        assert_eq!(
            grouped(&tasks, &f.id),
            [group(None, &["b", "a"]), group(Some("work"), &["w"])]
        );
    }

    #[test]
    fn a_drag_with_a_group_that_doesnt_show_the_task_is_not_found() {
        let (_, tasks, f) = group_fixture();
        let (x, y, z) = (id_of(&tasks, "x"), id_of(&tasks, "y"), id_of(&tasks, "z"));
        for (group, task, before) in [
            (Some("private"), &x, None),
            (Some("work"), &x, Some(&y)),
            (None, &x, None),
            (Some("home"), &x, None),
            (Some("work"), &z, None),
        ] {
            let e = tasks
                .move_in_filter(&f.id, group, task, before.map(String::as_str), NOW)
                .unwrap_err();
            assert_eq!(e.kind(), io::ErrorKind::NotFound, "{group:?}");
        }
    }

    #[test]
    fn a_drop_among_one_priority_in_a_group_keeps_the_sort_and_any_other_turns_manual() {
        let (_, tasks) = open();
        let tag = vec!["w".to_owned()];
        tasks.add("p1", 1, &tag, None).unwrap();
        tasks.add("a4", 4, &tag, None).unwrap();
        tasks.add("b4", 4, &tag, None).unwrap();
        tasks.add("plain1", 1, &[], None).unwrap();
        tasks.add("plain4", 4, &[], None).unwrap();
        let f = tasks.create_filter("F", "*", "@w", NOW).unwrap();
        tasks.set_sort(&f.id, ASCENDING, NOW).unwrap();
        drag(&tasks, &f, Some("w"), "b4", Some("a4"));
        assert_eq!(tasks.filters(NOW).unwrap()[0].sort, ASCENDING);
        assert_eq!(
            grouped(&tasks, &f.id)[1],
            group(Some("w"), &["p1", "b4", "a4"])
        );
        drag(&tasks, &f, Some("w"), "b4", Some("p1"));
        assert_eq!(tasks.filters(NOW).unwrap()[0].sort, FilterSort::Manual);
        assert_eq!(
            grouped(&tasks, &f.id),
            [
                group(None, &["plain1", "plain4"]),
                group(Some("w"), &["b4", "p1", "a4"])
            ]
        );
    }

    #[test]
    fn manual_from_priority_keeps_the_order_shown_in_every_group() {
        let (_, tasks) = open();
        let tag = vec!["w".to_owned()];
        tasks.add("low", 4, &tag, None).unwrap();
        tasks.add("high", 1, &tag, None).unwrap();
        tasks.add("plain low", 4, &[], None).unwrap();
        tasks.add("plain high", 1, &[], None).unwrap();
        let f = tasks.create_filter("F", "*", "@w", NOW).unwrap();
        tasks.set_sort(&f.id, ASCENDING, NOW).unwrap();
        tasks.set_sort(&f.id, FilterSort::Manual, NOW).unwrap();
        assert_eq!(
            grouped(&tasks, &f.id),
            [
                group(None, &["plain high", "plain low"]),
                group(Some("w"), &["high", "low"]),
            ]
        );
    }

    #[test]
    fn a_new_group_starts_in_the_order_shown_before_and_one_taken_out_starts_over() {
        let (_, tasks) = open();
        add(&tasks, "a", &["w"]);
        add(&tasks, "b", &["w"]);
        add(&tasks, "c", &["w"]);
        let f = tasks.create_filter("F", "*", "", NOW).unwrap();
        drag(&tasks, &f, None, "c", Some("a"));
        tasks.edit_filter(&f.id, "F", "*", "@w", NOW).unwrap();
        assert_eq!(
            grouped(&tasks, &f.id)[1],
            group(Some("w"), &["c", "a", "b"])
        );
        drag(&tasks, &f, Some("w"), "b", Some("c"));
        tasks.edit_filter(&f.id, "F", "*", "", NOW).unwrap();
        tasks.edit_filter(&f.id, "F", "*", "@w", NOW).unwrap();
        // Started over: neither the Group's drag nor the old Filter order stays.
        assert_eq!(
            grouped(&tasks, &f.id)[1],
            group(Some("w"), &["a", "b", "c"])
        );
    }

    #[test]
    fn places_go_when_a_task_leaves_its_group_or_the_group_leaves_group_by() {
        let (files, tasks, f) = group_fixture();
        drag(&tasks, &f, Some("work"), "xy", Some("x"));
        drag(&tasks, &f, Some("private"), "xy", Some("y"));
        let places = || {
            let text = files
                .read(Path::new(&format!("Filters/{}.md", f.id)))
                .unwrap();
            places_of(&Document::parse(&text).unwrap())
        };
        let xy = id_of(&tasks, "xy");
        tasks.remove_tag(&xy, "private").unwrap();
        drag(&tasks, &f, Some("work"), "xy", None); // a write of the Filter's file
        let places = places();
        assert!(
            places[&Some("work".to_owned())]
                .iter()
                .any(|(id, _)| *id == xy)
        );
        assert!(
            places[&Some("private".to_owned())]
                .iter()
                .all(|(id, _)| *id != xy)
        );
        tasks
            .edit_filter(&f.id, "All", "*", "@private", NOW)
            .unwrap();
        assert!(!places_of_group(&files, &f, "work"));
    }

    #[test]
    fn deleting_a_tag_takes_it_out_of_every_group_by_with_its_places() {
        let (files, tasks, f) = group_fixture();
        drag(&tasks, &f, Some("work"), "xy", Some("x"));
        let other = tasks
            .create_filter("O", "*", "@private @work", NOW)
            .unwrap();
        tasks.delete_tag("work").unwrap();
        let listed = tasks.filters(NOW).unwrap();
        assert_eq!(listed[0].group_by, ["private"]);
        assert_eq!(listed[1].group_by, ["private"]);
        assert!(!places_of_group(&files, &f, "work"));
        assert!(
            grouped(&tasks, &other.id)
                .iter()
                .all(|g| g.0.as_deref() != Some("work"))
        );
        assert!(!tasks.tags().contains("work"));
        tasks.delete_tag("work").unwrap(); // safe to repeat
    }

    #[test]
    fn renaming_a_tag_rewrites_queries_and_group_bys_and_keeps_the_groups_places() {
        let (files, tasks, f) = group_fixture();
        drag(&tasks, &f, Some("work"), "xy", Some("x"));
        let named = tasks
            .create_filter("N", "@work & !@x | @wo*", "@private @work", NOW)
            .unwrap();
        let other = tasks.create_filter("O", "@private", "", NOW).unwrap();
        let text = |f: &Filter| {
            files
                .read(Path::new(&format!("Filters/{}.md", f.id)))
                .unwrap()
        };
        let untouched = text(&other);
        let rows = |id: &str| -> Vec<Vec<String>> {
            grouped(&tasks, id).into_iter().map(|g| g.1).collect()
        };
        let before = rows(&f.id);

        tasks.rename_tag("work", "job").unwrap();

        let listed = tasks.filters(NOW).unwrap();
        assert_eq!(listed[0].group_by, ["job", "private"]);
        assert_eq!(listed[1].query, "@job & !@x | @wo*");
        assert_eq!(listed[1].group_by, ["private", "job"]);
        assert!(!places_of_group(&files, &f, "work"));
        assert!(places_of_group(&files, &f, "job"));
        assert_eq!(rows(&f.id), before);
        assert_eq!(text(&other), untouched);
        assert!(!tasks.tags().contains("work"));
        let again = text(&named);
        tasks.rename_tag("work", "job").unwrap_err(); // `work` is unknown now
        assert_eq!(text(&named), again);
    }

    #[test]
    fn merging_tags_keeps_one_group_where_the_target_was_with_its_order_and_the_old_only_tasks_after()
     {
        let (files, tasks, f) = group_fixture(); // Grouped by `@work @private`
        drag(&tasks, &f, Some("private"), "xy", Some("y"));
        let named = tasks
            .create_filter("N", "@work | @private", "@private @work", NOW)
            .unwrap();

        tasks.rename_tag("work", "private").unwrap();

        let listed = tasks.filters(NOW).unwrap();
        assert_eq!(listed[0].group_by, ["private"]);
        assert_eq!(listed[1].query, "@private | @private");
        assert_eq!(listed[1].group_by, ["private"]);
        assert_eq!(
            grouped(&tasks, &f.id)[1],
            group(Some("private"), &["xy", "y", "x"])
        );
        assert!(!places_of_group(&files, &f, "work"));
        assert_eq!(grouped(&tasks, &named.id).len(), 2);
        assert!(!tasks.tags().contains("work"));
    }

    #[test]
    fn merging_tags_appends_the_old_only_tasks_in_their_manual_order() {
        let (_, tasks) = open();
        let (a, b) = (add(&tasks, "a", &["wrok"]), add(&tasks, "b", &["wrok"]));
        let (v, w) = (add(&tasks, "v", &["work"]), add(&tasks, "w", &["work"]));
        let f = tasks.create_filter("All", "*", "@work @wrok", NOW).unwrap();
        // Against the order of their IDs, in which the Filter file lists them.
        let (first, second) = if a > b { ("a", "b") } else { ("b", "a") };
        let (top, bottom) = if v > w { ("v", "w") } else { ("w", "v") };
        for (group, task) in [
            ("wrok", first),
            ("wrok", second),
            ("work", top),
            ("work", bottom),
        ] {
            drag(&tasks, &f, Some(group), task, None); // to the end
        }

        tasks.rename_tag("wrok", "work").unwrap();

        assert_eq!(
            grouped(&tasks, &f.id),
            [
                group(None, &[]),
                group(Some("work"), &[top, bottom, first, second])
            ]
        );
    }

    #[test]
    fn a_group_by_tag_missing_from_the_tags_file_returns_grey_when_filters_are_read() {
        let (_, tasks, _) = group_fixture();
        tasks.set_tag_color("work", Some("#d0021b")).unwrap();
        tasks.forget_tag("work").unwrap(); // a Delete racing the edit
        tasks.filters(NOW).unwrap();
        assert!(tasks.tags().contains("work"));
        assert_eq!(
            tasks
                .tags()
                .list()
                .iter()
                .find(|t| t.name == "work")
                .unwrap()
                .color,
            None
        );
    }

    fn places_of_group(files: &MemoryFiles, f: &Filter, tag: &str) -> bool {
        let text = files
            .read(Path::new(&format!("Filters/{}.md", f.id)))
            .unwrap();
        places_of(&Document::parse(&text).unwrap()).contains_key(&Some(tag.to_owned()))
    }

    #[test]
    fn revert_puts_a_task_back_at_its_old_place_in_each_group() {
        let (_, tasks, f) = group_fixture();
        drag(&tasks, &f, Some("work"), "xy", Some("x"));
        drag(&tasks, &f, Some("private"), "xy", Some("y"));
        let xy = id_of(&tasks, "xy");
        tasks.close(&xy).unwrap();
        tasks
            .edit_filter(&f.id, "Renamed", "*", "@work @private", NOW)
            .unwrap();
        tasks.revert();
        let groups = grouped(&tasks, &f.id);
        assert_eq!(groups[1], group(Some("work"), &["xy", "x"]));
        assert_eq!(groups[2], group(Some("private"), &["xy", "y"]));
    }
}
