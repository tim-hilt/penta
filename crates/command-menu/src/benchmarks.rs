//! Benchmark for a full query (`make bench`; procedure and results:
//! docs/performance-benchmarks.md): every text matched, over 2,000 Tasks,
//! 2,000 Notes and 500 Bookmarks with Articles, on disk. The bar is 100 ms:
//! going over is reported, not a failure, and calls for an issue in
//! `.scratch/`.

use super::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const TASKS: usize = 2000;
const NOTES: usize = 2000;
const BOOKMARKS: usize = 500;
const RUNS: usize = 5;
const BAR: Duration = Duration::from_millis(100);
/// Slice size a client scans between two checks for input.
const SLICE: usize = 50;
/// Absent from every Title and in the text of one Item in ten, so that the
/// scan reads everything and finds some.
const QUERY: &str = "zebra";

/// A folder that removes itself.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Self(std::env::temp_dir().join(format!("pkm-command-menu-{nanos}")))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.0));
    }
}

/// An ID of 12 letters that is unique for `i`.
fn id(i: usize) -> String {
    (0..12)
        .map(|d| (b'a' + (i / 26usize.pow(d) % 26) as u8) as char)
        .collect()
}

/// About 1 KB of prose, with the `QUERY` in it if `hit`.
fn prose(i: usize, hit: bool) -> String {
    let mut text =
        format!("Paragraph {i} of ordinary prose about café plans and reports. ").repeat(16);
    if hit {
        text.push_str(QUERY);
    }
    text
}

/// Writes `count` files named by `write`, which gets the ID and the index.
fn fill(dir: &Path, count: usize, write: impl Fn(&str, usize) -> String) {
    fs::create_dir_all(dir).unwrap();
    for i in 0..count {
        let id = id(i);
        fs::write(dir.join(format!("{id}.md")), write(&id, i)).unwrap();
    }
}

#[test]
#[ignore = "measurement; run in release, see docs/performance-benchmarks.md"]
fn a_full_query_over_4500_items() {
    let scratch = Scratch::new();
    let root = &scratch.0;
    fill(&root.join(Tasks::FOLDER), TASKS, |id, i| {
        format!(
            "---\nid: {id}\ntitle: Task {i}\npriority: 2\nupdated: 2024-01-01T00:00:00Z\n---\n{}",
            prose(i, i % 10 == 0)
        )
    });
    fill(&root.join(Notes::FOLDER), NOTES, |id, i| {
        format!(
            "---\nid: {id}\ntitle: Note {i}\nupdated: 2024-01-01T00:00:00Z\n---\n{}",
            prose(i, i % 10 == 0)
        )
    });
    fill(&root.join(Bookmarks::FOLDER), BOOKMARKS, |id, i| {
        format!(
            "---\nid: {id}\naddress: https://example.com/{i}\ntitle: Bookmark {i}\nsite: example.com\nsaved: 2024-01-01T00:00:00Z\n---\n{}",
            prose(i, i % 10 == 0).repeat(4)
        )
    });
    let tasks = Tasks::open(root.join(Tasks::FOLDER)).unwrap();
    let notes = Notes::open(root.join(Notes::FOLDER)).unwrap();
    let bookmarks = Bookmarks::open(root.join(Bookmarks::FOLDER)).unwrap();
    let themes = [Theme {
        id: "excalidraw".into(),
        name: "excalidraw".into(),
    }];
    let menu = CommandMenu {
        tasks: &tasks,
        notes: &notes,
        bookmarks: &bookmarks,
        drawings: &[],
        books: None,
        context: Context::Notes,
        clipboard: "",
        look: Look {
            themes: &themes,
            theme: "excalidraw",
            appearance: Appearance::System,
        },
        recent: &[],
        disk_files: DiskFiles::default(),
    };
    let mut field = QuickAdd::new();
    field.replace(0, 0, QUERY);

    let mut best = Duration::MAX;
    let mut found = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        let mut search = menu.search(&field).unwrap();
        while search.step(&menu, SLICE) {}
        found = search.rows().len();
        best = best.min(start.elapsed());
    }
    println!(
        "command menu query over {TASKS} Tasks, {NOTES} Notes, {BOOKMARKS} Bookmarks \
         ({found} rows, best of {RUNS}): {best:?} ({} the {BAR:?} bar)",
        if best <= BAR { "within" } else { "OVER" }
    );
    assert!(found > 0, "the query finds nothing: the data is wrong");
}
