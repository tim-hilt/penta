//! Benchmark for the Tasks screen (`make bench`; procedure and results:
//! docs/performance-benchmarks.md).
//!
//! The always-on test keeps the generated folder honest; the ignored one
//! measures what a screen asks the store for after one change, over 1,000 Task
//! files on disk.

use super::tests::Scratch;
use super::*;
use crate::due::NOW;
use std::time::{Duration, Instant};

const TASKS: usize = 1000;
const RUNS: usize = 5;

/// Writes `TASKS` Task files and three Filters, and returns the Task IDs. In
/// every ten Tasks: a Parent with three Subtasks, then two Tasks with a Tag
/// each, one of them Blocked by the other, and then plain ones. Tags cycle
/// through `@a`, `@b` and `@c`.
fn generate(tasks: &Tasks) -> Vec<ItemId> {
    let mut entropy = Entropy::from_system();
    let ids: Vec<ItemId> = (0..TASKS).map(|_| ItemId::new(&mut entropy)).collect();
    for (i, id) in ids.iter().enumerate() {
        let mut file = Document::default();
        file.set_scalar("id", id.as_str());
        file.set_scalar("title", format!("Task {i}"));
        file.set_scalar("priority", (1 + i % 4).to_string());
        set_list(&mut file, TAGS, vec![["a", "b", "c"][i % 3].to_owned()]);
        match i % 10 {
            1..=3 => {
                file.set_scalar("parent", ids[i - i % 10].as_str());
                file.set_scalar(SUBTASK_POSITION, (i % 10).to_string());
            }
            5 => set_list(&mut file, BLOCKED_BY, vec![ids[i - 1].to_string()]),
            _ => {}
        }
        // Whole seconds, as `create` writes them, so the order is by index.
        let created = iso8601((i as f64 + 1.0) * 1000.0);
        file.set_scalar(CREATED, &created);
        file.set_scalar("updated", &created);
        tasks.write(id, &file, Overwrite::No).unwrap();
    }
    for (title, query, group_by) in [("All", "*", "@a @b"), ("A", "@a", ""), ("B", "@b", "")] {
        tasks.create_filter(title, query, group_by, NOW).unwrap();
    }
    ids
}

/// What a Tasks screen asks for after a change: the Filters with their counts,
/// the first Filter's Groups, and the Subtasks of each row that has some (the
/// ones a client can unfold).
fn screen(tasks: &Tasks) -> usize {
    let filters = tasks.filters(NOW).unwrap();
    let groups = tasks.filter_groups(&filters[0].id, NOW).unwrap();
    let mut subtasks = 0;
    for row in groups
        .iter()
        .flat_map(|g| &g.rows)
        .filter(|r| r.open_subtasks > 0)
    {
        subtasks += tasks.subtasks(&row.task.id).unwrap().len();
    }
    subtasks
}

#[test]
fn the_generated_folder_has_subtasks_and_blockers() {
    let dir = Scratch::new();
    let tasks = dir.store();
    generate(&tasks);
    let rows = tasks.rows().unwrap();
    assert_eq!(rows.len(), TASKS);
    assert_eq!(rows.iter().filter(|r| r.task.parent.is_some()).count(), 300);
    assert_eq!(tasks.filters(NOW).unwrap().len(), 3);
    let parent = rows.iter().find(|r| r.task.parent.is_none()).unwrap();
    assert_eq!(parent.open_subtasks, 3);
}

#[test]
#[ignore = "measurement; run in release, see docs/performance-benchmarks.md"]
fn a_tasks_screen_over_1000_tasks_after_one_change() {
    let dir = Scratch::new();
    let tasks = dir.store();
    let ids = generate(&tasks);
    let mut best = Duration::MAX;
    for run in 0..RUNS {
        // The change, outside the measurement.
        let title = format!("Changed {run}");
        tasks
            .edit(ids[0].as_str(), &title, "", 4, &[], None)
            .unwrap();
        let start = Instant::now();
        screen(&tasks);
        best = best.min(start.elapsed());
    }
    println!("tasks screen over {TASKS} Tasks (core, best of {RUNS}): {best:?}");
}
