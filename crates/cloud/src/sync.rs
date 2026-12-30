//! The native Sync runner (ADR-0016): answers the requests of the Sync step
//! machine (`step`, where the rules of ADR-0011 live) with file access in a
//! Context's folder and its Sync state folder, and the blocking `Storage`.
//! Syncs any number of Context folders one after the other (ADR-0020).

use std::cell::RefCell;
use std::fs::{self, File, TryLockError};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::merge::{Drawings, Merge};
use crate::round::Round;
use crate::step::{
    LocalFile, Marks, Next, Progress, Request, Response, StepOutcome, SyncStep, Synced,
};
use crate::storage::{Storage, write_file_atomically};

/// What this Device remembers of each Item of one Context folder at its last
/// Sync, in a folder of its own: never inside the Context folder, never
/// Synced. Forgotten on Disconnect (`forget`).
#[derive(Debug, Clone)]
pub struct SyncState {
    dir: PathBuf,
}

impl SyncState {
    /// The state in `dir`, created if missing.
    pub fn open(dir: impl Into<PathBuf>) -> io::Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(dir.join("bytes"))?;
        fs::create_dir_all(dir.join("markers"))?;
        fs::create_dir_all(dir.join("stamps"))?;
        Ok(Self { dir })
    }

    /// Deletes the state in `dir`, so that nothing is remembered: Disconnect.
    pub fn forget(dir: &Path) -> io::Result<()> {
        match fs::remove_dir_all(dir) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    fn get(&self, file: &str) -> io::Result<Option<Synced>> {
        let read = |kind: &str| match fs::read(self.dir.join(kind).join(file)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            other => other.map(Some),
        };
        // Either part missing (a crash between the two writes) is no history.
        let (Some(bytes), Some(marker)) = (read("bytes")?, read("markers")?) else {
            return Ok(None);
        };
        Ok(String::from_utf8(marker)
            .ok()
            .map(|marker| Synced { bytes, marker }))
    }

    /// The cloud blob's change marker as last seen, without the bytes.
    fn marker(&self, file: &str) -> io::Result<Option<String>> {
        match fs::read_to_string(self.dir.join("markers").join(file)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) if e.kind() == io::ErrorKind::InvalidData => Ok(None),
            other => other.map(Some),
        }
    }

    /// The stamp the local file had when it was read and found equal to the
    /// remembered bytes. Gone as soon as those change.
    fn stamp(&self, file: &str) -> io::Result<Option<String>> {
        match fs::read_to_string(self.dir.join("stamps").join(file)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) if e.kind() == io::ErrorKind::InvalidData => Ok(None),
            other => other.map(Some),
        }
    }

    /// Remembers that the local file with `stamp` holds the remembered bytes.
    /// `stamp` must have been taken before the read that showed it.
    fn set_stamp(&self, file: &str, stamp: &str) -> io::Result<()> {
        write_file_atomically(&self.dir.join("stamps").join(file), stamp.as_bytes())
    }

    fn remove_stamp(&self, file: &str) -> io::Result<()> {
        match fs::remove_file(self.dir.join("stamps").join(file)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    /// Remembers `bytes` and `marker`. The marker goes last: without it the
    /// bytes count for nothing. The stamp goes first: it says nothing about
    /// other bytes.
    fn set(&self, file: &str, bytes: &[u8], marker: &str) -> io::Result<()> {
        self.remove_stamp(file)?;
        write_file_atomically(&self.dir.join("bytes").join(file), bytes)?;
        write_file_atomically(&self.dir.join("markers").join(file), marker.as_bytes())
    }

    fn remove(&self, file: &str) -> io::Result<()> {
        for kind in ["stamps", "markers", "bytes"] {
            match fs::remove_file(self.dir.join(kind).join(file)) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        Ok(())
    }

    /// Forgets every name. Unlike `forget`, it keeps the folder and its lock.
    fn clear(&self) -> io::Result<()> {
        self.files()?.iter().try_for_each(|file| self.remove(file))
    }

    fn files(&self) -> io::Result<Vec<String>> {
        Ok(
            files_in(&self.dir.join("markers"), |name| !name.starts_with('.'))?
                .into_iter()
                .map(|(name, _)| name)
                .collect(),
        )
    }
}

/// Which file a local Drawing is, cheaply: its inode, modification time and
/// size. Sync writes files by renaming a new one into place, which gives a new
/// inode, and an edit in place changes the modification time. The text is
/// what the stamps folder holds.
fn stamp_of(meta: &fs::Metadata) -> LocalFile {
    #[cfg(unix)]
    let inode = std::os::unix::fs::MetadataExt::ino(meta);
    #[cfg(not(unix))]
    let inode = 0;
    let mtime_ns = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |t| t.as_nanos());
    LocalFile {
        file: String::new(),
        stamp: format!("{inode} {mtime_ns} {}", meta.len()),
        mtime_ms: (mtime_ns / 1_000_000) as u64,
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |t| t.as_millis() as u64)
}

/// One Context folder to Sync: its folder on this Device, what is remembered
/// of it, its cloud folder and its merge hook.
pub struct ContextFolder<'a> {
    pub dir: &'a Path,
    pub state: &'a SyncState,
    /// Folders that share a cloud folder share its storage, the same object.
    pub storage: &'a dyn Storage,
    pub merge: Arc<dyn Merge>,
}

/// How long `sync_once` waits for another Sync to finish.
const LOCK_WAIT: Duration = Duration::from_secs(5);
const LOCK_POLL: Duration = Duration::from_millis(20);

/// Another Sync (the app's loop or a one-shot) holds the Sync state.
#[derive(Debug, PartialEq, Eq)]
pub struct Busy;

/// Holds the exclusive lock on the Sync state of some Context folders until
/// dropped (the OS also releases it if the process dies).
struct StateLock(#[allow(dead_code)] Vec<File>);

/// Locks the `lock` file in each state folder, in order. Polls until all are
/// held, `wait` has passed (`None`: no limit) or `cancel` is set; gives up with
/// nothing held then, so two parties can't each hold half.
fn lock_states(
    folders: &[ContextFolder],
    wait: Option<Duration>,
    cancel: &AtomicBool,
) -> io::Result<Option<StateLock>> {
    let deadline = wait.map(|w| Instant::now() + w);
    let files = folders
        .iter()
        .map(|f| File::create(f.state.dir.join("lock")))
        .collect::<io::Result<Vec<_>>>()?;
    loop {
        let mut held = 0;
        for file in &files {
            match file.try_lock() {
                Ok(()) => held += 1,
                Err(TryLockError::WouldBlock) => break,
                Err(TryLockError::Error(e)) => return Err(e),
            }
        }
        if held == files.len() {
            return Ok(Some(StateLock(files)));
        }
        for file in &files[..held] {
            file.unlock()?;
        }
        if cancel.load(Relaxed) || deadline.is_some_and(|d| Instant::now() >= d) {
            return Ok(None);
        }
        std::thread::sleep(LOCK_POLL);
    }
}

/// The Sync of the app's loop: `sync_folders` once no other Sync holds the
/// state, waiting as long as it takes. Gives no outcomes when `cancel` is set
/// meanwhile.
pub fn sync_context_folders(
    folders: &[ContextFolder],
    cancel: &AtomicBool,
    progress: &dyn Fn(Progress),
) -> Vec<StepOutcome> {
    match lock_states(folders, None, cancel) {
        Ok(Some(_lock)) => sync_folders(folders, cancel, progress),
        Ok(None) => Vec::new(),
        Err(error) => vec![failed(error)],
    }
}

/// A one-shot Sync of all `folders` for the CLI, with the same rules as
/// `sync_context_folders`. Waits briefly for a running Sync, then gives
/// `Busy` without touching any file.
pub fn sync_once(
    folders: &[ContextFolder],
    cancel: &AtomicBool,
    progress: &dyn Fn(Progress),
) -> Result<Vec<StepOutcome>, Busy> {
    sync_once_waiting(folders, LOCK_WAIT, cancel, progress)
}

fn sync_once_waiting(
    folders: &[ContextFolder],
    wait: Duration,
    cancel: &AtomicBool,
    progress: &dyn Fn(Progress),
) -> Result<Vec<StepOutcome>, Busy> {
    match lock_states(folders, Some(wait), cancel) {
        Ok(Some(_lock)) => Ok(sync_folders(folders, cancel, progress)),
        Ok(None) => Err(Busy),
        Err(error) => Ok(vec![failed(error)]),
    }
}

/// The outcome of a Sync that could not even take the lock.
fn failed(error: io::Error) -> StepOutcome {
    StepOutcome {
        error: Some(error),
        ..StepOutcome::default()
    }
}

/// Runs one Sync step for each of `folders` in turn, and lists each cloud
/// folder once when nothing changed. Stops as soon as `cancel` is set, also in
/// the middle of a transfer, or once access is lost. Gives the outcome of each
/// folder that ran, in order.
///
/// `progress` counts the transfers of all folders together: each folder adds
/// its own once it knows them, so the total grows as the folders come up
/// (`Round`).
fn sync_folders(
    folders: &[ContextFolder],
    cancel: &AtomicBool,
    progress: &dyn Fn(Progress),
) -> Vec<StepOutcome> {
    let round = RefCell::new(Round::default());
    for folder in folders {
        let outcome = sync_context_folder(folder, folders, cancel, &|p| {
            let all = round.borrow_mut().progress(p);
            progress(all);
        });
        if !round.borrow_mut().folder_ended(outcome) || cancel.load(Relaxed) {
            break;
        }
    }
    let round = round.into_inner();
    let settles = round.went_through() && round.outcomes().len() == folders.len();
    let mut outcomes = round.into_outcomes();
    if settles {
        settle(folders, &mut outcomes);
    }
    outcomes
}

/// Lets each Context settle its folder after all were Synced, once every
/// folder ran without error and if Items arrived in it; what it changed is
/// reported with the folder's, and uploaded by the next step.
fn settle(folders: &[ContextFolder], outcomes: &mut [StepOutcome]) {
    for (folder, outcome) in folders.iter().zip(outcomes) {
        if outcome.changed.is_empty() {
            continue;
        }
        match folder.merge.settle(folder.dir, &outcome.changed) {
            Ok(names) => outcome.changed.extend(names),
            Err(error) => outcome.error = Some(error),
        }
    }
}

/// `sync_context_folders` for the Drawings folder alone.
pub fn sync_step(
    drawings: &Path,
    state: &SyncState,
    storage: &dyn Storage,
    cancel: &AtomicBool,
) -> StepOutcome {
    sync_step_reporting(drawings, state, storage, cancel, &|_| {})
}

/// `sync_step`, calling `progress` once the number of Drawings to transfer is
/// known and after each one.
pub fn sync_step_reporting(
    drawings: &Path,
    state: &SyncState,
    storage: &dyn Storage,
    cancel: &AtomicBool,
    progress: &dyn Fn(Progress),
) -> StepOutcome {
    let folder = ContextFolder {
        dir: drawings,
        state,
        storage,
        merge: Arc::new(Drawings),
    };
    // No outcome if cancelled while waiting for the lock: nothing happened.
    let outcomes = sync_context_folders(&[folder], cancel, progress);
    outcomes.into_iter().next().unwrap_or_default()
}

/// One step for `folder`, one of `all` the folders of the round.
fn sync_context_folder(
    folder: &ContextFolder,
    all: &[ContextFolder],
    cancel: &AtomicBool,
    progress: &dyn Fn(Progress),
) -> StepOutcome {
    let runner = Runner {
        dir: folder.dir,
        state: folder.state,
        storage: folder.storage,
        sharing: (all.iter())
            .filter(|other| std::ptr::addr_eq(other.storage, folder.storage))
            .map(|other| other.state)
            .collect(),
        merge: &*folder.merge,
        cancel,
    };
    let mut step = SyncStep::new(now_ms(), Arc::clone(&folder.merge));
    let mut reported = None;
    let mut reply = None;
    loop {
        let next = step.resume(reply.take());
        if step.progress() != reported {
            reported = step.progress();
            if let Some(p) = reported {
                progress(p);
            }
        }
        let Next::Request(request) = next else {
            let Next::Done(outcome) = next else {
                unreachable!()
            };
            return outcome;
        };
        if cancel.load(Relaxed) {
            return step.cancel();
        }
        let result = runner.answer(request);
        // Whatever the error, cancelling is why the transfer failed.
        if result.is_err() && cancel.load(Relaxed) {
            return step.cancel();
        }
        reply = Some(result);
    }
}

struct Runner<'a> {
    dir: &'a Path,
    state: &'a SyncState,
    storage: &'a dyn Storage,
    /// What is remembered of the cloud folder: this folder's state, and that
    /// of the others that share it.
    sharing: Vec<&'a SyncState>,
    merge: &'a dyn Merge,
    cancel: &'a AtomicBool,
}

impl Runner<'_> {
    fn answer(&self, request: Request) -> io::Result<Response> {
        Ok(match request {
            Request::ListCloud => Response::Cloud(self.storage.list()?),
            Request::ListLocal => Response::Local(self.list_local()?),
            Request::ReadLocal { file } => Response::Bytes(self.read_local(&file)?),
            Request::ReadMarks { file } => Response::Marks(Marks {
                marker: self.state.marker(&file)?,
                stamp: self.state.stamp(&file)?,
            }),
            Request::ReadSynced { file } => Response::Synced(self.state.get(&file)?),
            Request::ListSynced => Response::Names(self.state.files()?),
            Request::WriteSynced {
                file,
                bytes,
                marker,
            } => {
                self.state.set(&file, &bytes, &marker)?;
                Response::Done
            }
            Request::WriteStamp { file, stamp } => {
                self.state.set_stamp(&file, &stamp)?;
                Response::Done
            }
            Request::ForgetSynced { file } => {
                self.state.remove(&file)?;
                Response::Done
            }
            Request::ForgetCloudFolder => {
                self.sharing.iter().try_for_each(|state| state.clear())?;
                Response::Done
            }
            Request::Download { file } => Response::Bytes(self.download(&file)?),
            Request::Upload { file, bytes } => {
                let mut data = Cancellable {
                    inner: &bytes[..],
                    cancel: self.cancel,
                };
                self.storage.put(&file, &mut data)?;
                Response::Done
            }
            Request::DeleteCloud { file } => {
                self.storage.delete(&file)?;
                Response::Done
            }
            Request::WriteLocal {
                file,
                bytes,
                expected,
            } => Response::Happened(
                if self.read_local(&file)?.as_deref() == expected.as_deref() {
                    write_file_atomically(&self.dir.join(&file), &bytes)?;
                    true
                } else {
                    false
                },
            ),
            Request::RenameLocal { from, to, expected } => Response::Happened(
                if self.read_local(&from)?.as_deref() == Some(&expected[..]) {
                    fs::rename(self.dir.join(&from), self.dir.join(&to))?;
                    true
                } else {
                    false
                },
            ),
            Request::DeleteLocal { file, expected } => Response::Happened(
                if self.read_local(&file)?.as_deref() == Some(&expected[..]) {
                    fs::remove_file(self.dir.join(&file))?;
                    true
                } else {
                    false
                },
            ),
        })
    }

    fn list_local(&self) -> io::Result<Vec<LocalFile>> {
        Ok(files_in(self.dir, |name| self.merge.accepts(name))?
            .into_iter()
            .map(|(file, meta)| LocalFile {
                file,
                ..stamp_of(&meta)
            })
            .collect())
    }

    fn read_local(&self, file: &str) -> io::Result<Option<Vec<u8>>> {
        match fs::read(self.dir.join(file)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            // Not a file (a folder called so): not an Item.
            Err(e) if e.kind() == io::ErrorKind::IsADirectory => Ok(None),
            other => other.map(Some),
        }
    }

    /// The cloud's Drawing, if it is still there.
    fn download(&self, file: &str) -> io::Result<Option<Vec<u8>>> {
        let Some(data) = self.storage.get(file)? else {
            return Ok(None);
        };
        let mut bytes = Vec::new();
        Cancellable {
            inner: data,
            cancel: self.cancel,
        }
        .read_to_end(&mut bytes)?;
        Ok(Some(bytes))
    }
}

/// A reader that fails once `cancel` is set, so that a running transfer stops.
struct Cancellable<'a, R> {
    inner: R,
    cancel: &'a AtomicBool,
}

impl<R: Read> Read for Cancellable<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.cancel.load(Relaxed) {
            return Err(io::Error::other("cancelled"));
        }
        self.inner.read(buf)
    }
}

/// The files in `dir` that `wanted` accepts by name, with their metadata,
/// from one scan.
fn files_in(dir: &Path, wanted: impl Fn(&str) -> bool) -> io::Result<Vec<(String, fs::Metadata)>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if wanted(&name) {
            let meta = entry.metadata()?;
            if meta.is_file() {
                files.push((name, meta));
            }
        }
    }
    Ok(files)
}

#[cfg(test)]
mod tests;
