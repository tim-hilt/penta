//! The exclusive lock in the Sync state folder: the app's loop and the CLI's
//! one-shot Sync never run at once.

use std::fs;
use std::io::{self, Read};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use std::thread;
use std::time::Duration;

use super::super::{Busy, lock_states, sync_once_waiting};
use crate::storage::contract::{Scratch, put_bytes};
use crate::{
    Blob, ContextFolder, DirStorage, Drawings, Storage, SyncState, sync_context_folders, sync_once,
    sync_step,
};

/// A cloud folder that counts the Syncs inside it at once, and can fail.
struct Probe {
    inner: DirStorage,
    inside: AtomicU32,
    most: AtomicU32,
    lists: AtomicU32,
    fail: AtomicBool,
}

impl Probe {
    fn new(dir: &Scratch) -> Self {
        Probe {
            inner: DirStorage::open(&dir.0).unwrap(),
            inside: AtomicU32::new(0),
            most: AtomicU32::new(0),
            lists: AtomicU32::new(0),
            fail: AtomicBool::new(false),
        }
    }
}

impl Storage for Probe {
    fn put(&self, name: &str, data: &mut dyn Read) -> io::Result<()> {
        self.inner.put(name, data)
    }
    fn get(&self, name: &str) -> io::Result<Option<Box<dyn Read + Send>>> {
        self.inner.get(name)
    }
    fn list(&self) -> io::Result<Option<Vec<Blob>>> {
        self.lists.fetch_add(1, SeqCst);
        let now = self.inside.fetch_add(1, SeqCst) + 1;
        self.most.fetch_max(now, SeqCst);
        thread::sleep(Duration::from_millis(100));
        self.inside.fetch_sub(1, SeqCst);
        if self.fail.load(SeqCst) {
            return Err(io::Error::other("offline"));
        }
        self.inner.list()
    }
    fn delete(&self, name: &str) -> io::Result<()> {
        self.inner.delete(name)
    }
}

struct Setup {
    dir: Scratch,
    state: Scratch,
    _cloud: Scratch,
    probe: Probe,
}

impl Setup {
    fn new() -> Self {
        let cloud = Scratch::new("lock-cloud");
        let probe = Probe::new(&cloud);
        Setup {
            dir: Scratch::new("lock-dir"),
            state: Scratch::new("lock-state"),
            _cloud: cloud,
            probe,
        }
    }
}

fn with<R>(setup: &Setup, f: impl FnOnce(&[ContextFolder]) -> R) -> R {
    // What the app and the CLI each do: open the state anew.
    let state = SyncState::open(&setup.state.0).unwrap();
    let folder = ContextFolder {
        dir: &setup.dir.0,
        state: &state,
        storage: &setup.probe,
        merge: Arc::new(Drawings),
    };
    f(&[folder])
}

#[test]
fn a_one_shot_sync_reports_busy_without_touching_anything() {
    let setup = Setup::new();
    put_bytes(&setup.probe, "a.drawing", b"{}");
    let cancel = AtomicBool::new(false);
    with(&setup, |folders| {
        let held = lock_states(folders, None, &cancel).unwrap().unwrap();
        let busy = sync_once_waiting(folders, Duration::from_millis(50), &cancel, &|_| {});
        assert_eq!(busy.err(), Some(Busy));
        drop(held);
    });
    assert_eq!(setup.probe.lists.load(SeqCst), 0);
    assert_eq!(fs::read_dir(&setup.dir.0).unwrap().count(), 0);
}

#[test]
fn the_loop_and_a_one_shot_sync_never_run_at_once() {
    let setup = Setup::new();
    let cancel = AtomicBool::new(false);
    thread::scope(|scope| {
        scope.spawn(|| with(&setup, |f| sync_context_folders(f, &cancel, &|_| {})));
        scope.spawn(|| with(&setup, |f| sync_once(f, &cancel, &|_| {}).unwrap()));
    });
    assert_eq!(setup.probe.lists.load(SeqCst), 2);
    assert_eq!(setup.probe.most.load(SeqCst), 1);
}

#[test]
fn the_lock_is_released_after_a_failed_sync() {
    let setup = Setup::new();
    let cancel = AtomicBool::new(false);
    setup.probe.fail.store(true, SeqCst);
    let failed = with(&setup, |f| sync_once(f, &cancel, &|_| {}).unwrap());
    assert!(failed[0].error.is_some());
    setup.probe.fail.store(false, SeqCst);
    let again = with(&setup, |f| {
        sync_once_waiting(f, Duration::ZERO, &cancel, &|_| {})
    });
    assert!(again.unwrap()[0].error.is_none());
}

#[test]
fn a_sync_step_cancelled_while_waiting_for_the_lock_gives_an_empty_outcome() {
    let setup = Setup::new();
    let cancel = AtomicBool::new(true);
    with(&setup, |folders| {
        let _held = lock_states(folders, None, &AtomicBool::new(false)).unwrap();
        let outcome = sync_step(&setup.dir.0, folders[0].state, &setup.probe, &cancel);
        assert!(outcome.error.is_none() && outcome.changed.is_empty());
    });
    assert_eq!(setup.probe.lists.load(SeqCst), 0);
}
