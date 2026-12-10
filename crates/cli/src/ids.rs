//! Item ID prefixes (ADR-0021): how a person refers to a Task by a few
//! characters, and how `list` shows what to type.

use std::collections::HashMap;

use penta_tasks::Row;

use crate::Failure;

/// The fewest characters of an Item ID a prefix may have.
const MIN_PREFIX: usize = 4;

/// The Open Tasks, with their prefixes and Subtasks.
pub(crate) struct Index {
    rows: Vec<Row>,
    /// Every ID with the length of its shortest unique prefix, sorted by ID.
    shortest: Vec<(String, usize)>,
    /// The positions in `rows` of each Parent's Subtasks, in order.
    subtasks: HashMap<String, Vec<usize>>,
}

impl Index {
    pub fn new(rows: Vec<Row>) -> Self {
        let mut ids: Vec<&str> = rows.iter().map(|r| r.task.id.as_str()).collect();
        ids.sort_unstable();
        let common =
            |a: &str, b: &str| a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
        let shortest = (0..ids.len())
            .map(|i| {
                let before = i.checked_sub(1).map_or(0, |p| common(ids[p], ids[i]));
                let after = ids.get(i + 1).map_or(0, |n| common(ids[i], n));
                (ids[i].to_owned(), (before.max(after) + 1).max(MIN_PREFIX))
            })
            .collect();
        let mut subtasks: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, row) in rows.iter().enumerate() {
            if let Some(parent) = &row.task.parent {
                subtasks.entry(parent.clone()).or_default().push(i);
            }
        }
        Self {
            rows,
            shortest,
            subtasks,
        }
    }

    /// Every Open Task, in list order.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The shortest prefix of `id` no other Open Task's ID starts with, at
    /// least 4 characters. Whole `id` if it isn't an Open Task.
    pub fn shortest<'a>(&self, id: &'a str) -> &'a str {
        let at = self
            .shortest
            .binary_search_by(|(known, _)| known.as_str().cmp(id));
        let len = at.map_or(id.len(), |i| self.shortest[i].1);
        &id[..len.min(id.len())]
    }

    /// The ID and Title of the Open Task `id`, if it is one.
    pub fn title_of<'a>(&'a self, id: &'a str) -> Option<(&'a str, &'a str)> {
        let row = self.rows.iter().find(|r| r.task.id == id)?;
        Some((id, &row.task.title))
    }

    /// The direct Subtasks of `id`, in Subtask order.
    pub fn subtasks(&self, id: &str) -> Vec<&Row> {
        let positions = self.subtasks.get(id).map_or(&[][..], Vec::as_slice);
        positions.iter().map(|&i| &self.rows[i]).collect()
    }

    /// The one Open Task whose Item ID starts with `prefix`. Too short or
    /// ambiguous is a usage error (the latter lists the matches); unknown is
    /// a failure.
    pub fn resolve(&self, prefix: &str) -> Result<&Row, Failure> {
        if prefix.len() < MIN_PREFIX {
            return Err(Failure::Usage(format!(
                "an ID needs at least {MIN_PREFIX} characters: {prefix}"
            )));
        }
        let mut found = self.rows.iter().filter(|r| r.task.id.starts_with(prefix));
        match (found.next(), found.next()) {
            (Some(row), None) => Ok(row),
            (None, _) => Err(Failure::Failed(format!(
                "no Open Task starts with {prefix}"
            ))),
            _ => {
                let matches: String = (self.rows.iter())
                    .filter(|r| r.task.id.starts_with(prefix))
                    .map(|r| format!("\n  {} {}", r.task.id, r.task.title))
                    .collect();
                Err(Failure::Usage(format!(
                    "{prefix} matches several Tasks:{matches}"
                )))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use penta_tasks::Task;

    fn index(ids: &[&str]) -> Index {
        Index::new(
            ids.iter()
                .map(|id| Row {
                    task: Task {
                        id: id.to_string(),
                        title: format!("Task {id}"),
                        priority: 4,
                        due: None,
                        description: String::new(),
                        tags: vec![],
                        parent: None,
                        blocked: false,
                        blocked_by: vec![],
                    },
                    parent_title: None,
                    open_subtasks: 0,
                })
                .collect(),
        )
    }

    #[test]
    fn shortest_prefix_is_at_least_4_and_unique() {
        let index = index(&[
            "abcdefghijkl",
            "abcdxyzxyzxy",
            "abcdxyzzzzzz",
            "mnopqrstuvwx",
        ]);
        assert_eq!(index.shortest("mnopqrstuvwx"), "mnop");
        assert_eq!(index.shortest("abcdefghijkl"), "abcde");
        assert_eq!(index.shortest("abcdxyzxyzxy"), "abcdxyzx");
        assert_eq!(index.shortest("abcdxyzzzzzz"), "abcdxyzz");
    }

    #[test]
    fn resolve_takes_a_unique_prefix_of_4_or_more() {
        let index = index(&["abcdefghijkl", "abcdxyzxyzxy"]);
        assert_eq!(index.resolve("abcde").unwrap().task.id, "abcdefghijkl");
        assert_eq!(
            index.resolve("abcdxyzxyzxy").unwrap().task.id,
            "abcdxyzxyzxy"
        );
    }

    #[test]
    fn resolve_refuses_short_ambiguous_and_unknown_prefixes() {
        let index = index(&["abcdefghijkl", "abcdxyzxyzxy"]);
        assert!(matches!(index.resolve("abc"), Err(Failure::Usage(_))));
        let Err(Failure::Usage(message)) = index.resolve("abcd") else {
            panic!("ambiguous is a usage error")
        };
        assert!(
            message.contains("abcdefghijkl Task abcdefghijkl"),
            "{message}"
        );
        assert!(
            message.contains("abcdxyzxyzxy Task abcdxyzxyzxy"),
            "{message}"
        );
        assert!(matches!(index.resolve("zzzz"), Err(Failure::Failed(_))));
    }
}
