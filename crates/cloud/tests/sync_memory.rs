//! What a Sync step holds in memory, seen by an allocator that counts: in a
//! test binary of its own, as it counts for the whole process.

use penta_cloud::step::Marks;
use penta_cloud::{Blob, Books, Next, Request, Response, SyncStep};
use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counting;

static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: forwards to the system's allocator, which it only counts.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let held = HELD.fetch_add(layout.size(), Relaxed) + layout.size();
        PEAK.fetch_max(held, Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        HELD.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

const BOOKS: usize = 40;
const BOOK: usize = 1 << 20;

fn name(book: usize) -> String {
    format!("Book {book}.pdf")
}

/// The Book File `file`, made when asked for, as a disk gives it.
fn content(file: &str) -> Vec<u8> {
    let mut bytes = format!("%PDF-{file}").into_bytes();
    bytes.resize(BOOK, b'x');
    bytes
}

#[test]
fn a_first_sync_holds_a_few_books_at_a_time_not_the_library() {
    let mut uploaded: HashSet<String> = HashSet::new();
    let mut remembered: HashSet<String> = HashSet::new();
    let mut step = SyncStep::new(10_000, Arc::new(Books));
    let before = HELD.load(Relaxed);
    PEAK.store(before, Relaxed);

    let mut reply = None;
    let outcome = loop {
        let request = match step.resume(reply.take()) {
            Next::Done(outcome) => break outcome,
            Next::Request(request) => request,
        };
        reply = Some(Ok(match request {
            Request::ListCloud => Response::Cloud(Some(
                (uploaded.iter())
                    .map(|name| Blob {
                        name: name.clone(),
                        marker: "1".into(),
                    })
                    .collect(),
            )),
            Request::ListLocal => Response::Local(
                (0..BOOKS)
                    .map(|book| penta_cloud::step::LocalFile {
                        file: name(book),
                        stamp: "1".into(),
                        mtime_ms: 1,
                    })
                    .collect(),
            ),
            Request::ListSynced => Response::Names(Vec::new()),
            Request::ReadMarks { .. } => Response::Marks(Marks::default()),
            Request::ReadSynced { .. } => Response::Synced(None),
            Request::ReadLocal { file } | Request::Download { file } => {
                Response::Bytes(Some(content(&file)))
            }
            Request::Upload { file, bytes } => {
                assert!(bytes == content(&file));
                uploaded.insert(file);
                Response::Done
            }
            Request::WriteSynced { file, bytes, .. } => {
                assert!(bytes == content(&file));
                remembered.insert(file);
                Response::Done
            }
            other => panic!("unexpected {other:?}"),
        }));
    };

    assert!(outcome.error.is_none());
    assert_eq!((uploaded.len(), remembered.len()), (BOOKS, BOOKS));
    let peak = (PEAK.load(Relaxed) - before) / BOOK;
    assert!(peak <= 4, "held {peak} Books of {BOOKS} at once");
}
