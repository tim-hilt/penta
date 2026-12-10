//! Which Open Tasks `penta tasks list` shows, and how it lays them out.

use std::collections::{HashMap, HashSet};

use penta_tasks::{Now, Query, Row, Tasks};

use crate::Failure;
use crate::clock;
use crate::ids::Index;
use crate::tasks::task_line;

/// The Tasks `list` shows: those of the Filter titled `filter` in its Manual
/// order or Sort (all Open Tasks, oldest first, without one), narrowed by
/// `query`, which is `&`-ed onto the Filter's. An unknown Filter is a failure,
/// an invalid Query a usage error with the reason. Each Task appears once.
pub(crate) fn select(
    tasks: &Tasks,
    filter: Option<&str>,
    query: Option<&str>,
) -> Result<Vec<Row>, Failure> {
    let query = query
        .map(Query::parse)
        .transpose()
        .map_err(|e| Failure::Usage(format!("invalid query: {e}")))?;
    let now = clock::now();
    let mut rows = match filter {
        None => tasks.rows()?,
        Some(title) => in_filter(tasks, title, now)?,
    };
    if let Some(query) = query {
        rows.retain(|r| query.matches(&r.task.tags, r.task.due, now));
    }
    Ok(rows)
}

/// The Filter's Tasks, its Groups flattened in their order.
fn in_filter(tasks: &Tasks, title: &str, now: Now) -> Result<Vec<Row>, Failure> {
    let (id, _) = (tasks.filter_titles()?.into_iter())
        .find(|(_, t)| t == title)
        .ok_or_else(|| Failure::Failed(format!("no Filter titled {title}")))?;
    let mut seen = HashSet::new();
    let groups = tasks.filter_groups(&id, now)?;
    Ok((groups.into_iter().flat_map(|g| g.rows))
        .filter(|r| seen.insert(r.task.id.clone()))
        .collect())
}

/// One line per Task, a Subtask indented two spaces under its Parent. A
/// Subtask whose Parent isn't in `rows` stands on its own.
pub(crate) fn text(rows: &[Row], index: &Index) -> String {
    let present: HashSet<&str> = rows.iter().map(|r| r.task.id.as_str()).collect();
    let mut children: HashMap<&str, Vec<&Row>> = HashMap::new();
    let mut top = Vec::new();
    for row in rows {
        match row.task.parent.as_deref().filter(|p| present.contains(p)) {
            Some(parent) => children.entry(parent).or_default().push(row),
            None => top.push(row),
        }
    }
    let mut out = String::new();
    let mut pending: Vec<(&Row, usize)> = top.into_iter().rev().map(|r| (r, 0)).collect();
    while let Some((row, depth)) = pending.pop() {
        out.push_str(&format!(
            "{}{}\n",
            "  ".repeat(depth),
            task_line(&row.task, index)
        ));
        let below = children.get(row.task.id.as_str()).map_or(&[][..], |c| c);
        pending.extend(below.iter().rev().map(|r| (*r, depth + 1)));
    }
    out
}
