//! Cloud Backing and Sync (ADR-0012, `interface/cloud.bind`): sign-in, Connect,
//! the Sync loop and its observer. The logic lives in `penta-cloud`.

use std::convert::Infallible;
use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::transport::{HttpTransport, TransportSender};
use penta_cloud::folders;
use penta_cloud::{
    ConnectError, DirStorage, GoogleDriveStorage, HttpSender, Observer, OneDriveStorage, Progress,
    Status, Storage, SyncFolder, SyncLoop, SyncState, Timing, WebDavStorage,
};

/// What a Cloud Provider sends its HTTP with: the client's `transport`.
fn sender(transport: &Arc<dyn HttpTransport>) -> Arc<dyn HttpSender> {
    Arc::new(TransportSender(transport.clone()))
}

/// Connects to the WebDAV server at `url` as `username` with `password`, which
/// checks the server and creates the `penta` folder under `url` if it is
/// missing. Blocks while it talks to the server, so call it off the main thread. Keeps nothing: the client keeps the credentials.
pub fn connect_webdav(
    url: &str,
    username: &str,
    password: &str,
    transport: Arc<dyn HttpTransport>,
) -> Result<(), ConnectError> {
    // Any Context's will do: connecting checks the server and `penta`.
    let context = folders::FOLDERS[0].cloud;
    WebDavStorage::connect(url, username, password, context, sender(&transport)).map(drop)
}

/// Connects to iCloud Drive through `granted_directory`, the folder the user
/// picked: it must be iCloud Drive's root. Creates `penta` in it if
/// missing and returns its path, which `CloudSync::start_icloud_drive` Syncs
/// with. The client must have access to the folder while this and Sync run.
pub fn connect_icloud_drive(granted_directory: &str) -> Result<String, ConnectError> {
    penta_cloud::icloud::connect(granted_directory.as_ref())
        .map(|folder| folder.to_string_lossy().into_owned())
}

/// A Google Drive sign-in under way. The client shows `url` in the system's
/// web authentication session, listening for `callback_scheme`, and hands the
/// redirect it ends with to `finish`. If the user cancels the page, drop this
/// and do nothing else.
pub struct GoogleDriveSignIn {
    sign_in: Mutex<Option<penta_cloud::gdrive::SignIn>>,
    url: String,
    callback_scheme: String,
}

impl GoogleDriveSignIn {
    /// Starts signing in with the app's Google OAuth client `client_id`.
    pub fn start(client_id: &str, transport: Arc<dyn HttpTransport>) -> Result<Self, ConnectError> {
        let sign_in = penta_cloud::gdrive::SignIn::start(client_id, sender(&transport))?;
        Ok(Self {
            url: sign_in.url().to_owned(),
            callback_scheme: sign_in.callback_scheme(),
            sign_in: Mutex::new(Some(sign_in)),
        })
    }

    /// The sign-in page.
    pub fn url(&self) -> String {
        self.url.clone()
    }

    /// The URL scheme the page redirects to.
    pub fn callback_scheme(&self) -> String {
        self.callback_scheme.clone()
    }

    /// Finishes with the `redirect` URL the page ended at: creates
    /// `My Drive/penta` if missing. Refused consent is
    /// `AccessDenied`. Blocks while it talks to Google, so call it off the
    /// main thread. Keeps nothing: the client keeps the refresh token.
    pub fn finish(&self, redirect: &str) -> Result<penta_cloud::gdrive::Account, ConnectError> {
        let sign_in = self
            .sign_in
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
            .ok_or(ConnectError::SignInFailed)?;
        sign_in.finish(redirect)
    }
}

/// A OneDrive sign-in under way. The client shows `url` in the system's
/// web authentication session, listening for `callback_scheme`, and hands the
/// redirect it ends with to `finish`. If the user cancels the page, drop this
/// and do nothing else.
pub struct OneDriveSignIn {
    sign_in: Mutex<Option<penta_cloud::onedrive::SignIn>>,
    url: String,
    callback_scheme: String,
}

impl OneDriveSignIn {
    /// Starts signing in with the app's Microsoft OAuth client `client_id`.
    pub fn start(client_id: &str, transport: Arc<dyn HttpTransport>) -> Result<Self, ConnectError> {
        let sign_in = penta_cloud::onedrive::SignIn::start(client_id, sender(&transport))?;
        Ok(Self {
            url: sign_in.url().to_owned(),
            callback_scheme: sign_in.callback_scheme(),
            sign_in: Mutex::new(Some(sign_in)),
        })
    }

    /// The sign-in page.
    pub fn url(&self) -> String {
        self.url.clone()
    }

    /// The URL scheme the page redirects to.
    pub fn callback_scheme(&self) -> String {
        self.callback_scheme.clone()
    }

    /// Finishes with the `redirect` URL the page ended at: creates
    /// `Apps/penta`. Refused consent is
    /// `AccessDenied`, a work or school account `UnsupportedAccount`. Blocks while it talks to Microsoft, so call it off the
    /// main thread. Keeps nothing: the client keeps the refresh token.
    pub fn finish(&self, redirect: &str) -> Result<penta_cloud::onedrive::Account, ConnectError> {
        let sign_in = self
            .sign_in
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
            .ok_or(ConnectError::SignInFailed)?;
        sign_in.finish(redirect)
    }
}

/// Hears of a refresh token that replaced the one Sync was started with.
pub trait TokenObserver: Send + Sync {
    /// Keep `token` in the keychain instead of the old one. Called on a
    /// thread of the Sync loop.
    fn refresh_token_rotated(&self, token: String);
}

fn google_drive_storage(
    client_id: &str,
    refresh_token: &str,
    context: &str,
    tokens: Arc<dyn TokenObserver>,
    transport: &Arc<dyn HttpTransport>,
) -> Arc<GoogleDriveStorage> {
    Arc::new(GoogleDriveStorage::resume(
        client_id,
        refresh_token,
        context,
        sender(transport),
        move |token| tokens.refresh_token_rotated(token.to_owned()),
    ))
}

fn one_drive_storage(
    client_id: &str,
    refresh_token: &str,
    context: &str,
    tokens: Arc<dyn TokenObserver>,
    transport: &Arc<dyn HttpTransport>,
) -> Arc<OneDriveStorage> {
    Arc::new(OneDriveStorage::resume(
        client_id,
        refresh_token,
        context,
        sender(transport),
        move |token| tokens.refresh_token_rotated(token.to_owned()),
    ))
}

/// Asks the system to download files that are in iCloud Drive only.
pub trait Downloader: Send + Sync {
    /// Start downloading the file at `path`, which does not exist on the
    /// Device yet. Must not block.
    fn download(&self, path: String);
}

fn icloud_storage(
    folder: &str,
    context: &str,
    downloader: Arc<dyn Downloader>,
) -> Result<Arc<DirStorage>, SyncStartError> {
    let folder = Path::new(folder);
    // The folder that was granted.
    let root = folder.parent().unwrap_or(folder);
    DirStorage::open_downloading(root, folder.join(context), move |path| {
        downloader.download(path.to_string_lossy().into_owned());
    })
    .map(Arc::new)
    // The grant is gone: the status then says so.
    .map_err(|_| SyncStartError::AccessLost)
}

/// Hears what Sync did to the Context folders.
pub trait SyncObserver: Send + Sync {
    /// Sync wrote or deleted files that `context` shows: its list should read
    /// again. `names` are the Items' (without extension for Drawings, Tasks
    /// and Notes; with it for Books and Bookmarks, except the
    /// Bookmarks' ids, which stand for the Bookmark itself; a rename is the old
    /// name and the new one). A change can tell several Contexts. Called on a
    /// thread of the Sync loop, not the main thread.
    fn changed(&self, context: folders::Context, names: Vec<String>);

    /// Items are being transferred: `done` of `total`. `total` is 0 once
    /// the step is over. Also on the Sync loop's thread.
    fn progress(&self, done: u32, total: u32);

    /// The status changed.
    fn status(&self, status: Status);
}

/// Hands what the loop does to the foreign observer.
struct ForeignObserver(Arc<dyn SyncObserver>);

impl Observer for ForeignObserver {
    fn changed(&self, folder: &str, names: Vec<String>) {
        for &context in folders::tells(folder) {
            self.0.changed(context, names.clone());
        }
    }
    fn progress(&self, progress: Option<Progress>) {
        let (done, total) = progress.map_or((0, 0), |p| (p.done, p.total));
        self.0.progress(done, total);
    }
    fn status(&self, status: Status) {
        self.0.status(status);
    }
}

/// Why Sync could not start.
#[derive(Debug)]
pub enum SyncStartError {
    /// The WebDAV URL doesn't start with `https://`.
    NotHttps,
    /// The folder for the Sync state could not be made.
    StateUnavailable,
    /// iCloud Drive's folder cannot be opened: the grant is lost.
    AccessLost,
}

impl fmt::Display for SyncStartError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

/// The folders Sync works in on this Device.
#[derive(Debug)]
pub struct SyncDirectories {
    /// Holds the Context folders (`Drawings`, `Books`, `Tasks`, ...), which
    /// Sync creates if missing.
    pub root: String,
    /// What Sync remembers: outside the Context folders, never Synced itself.
    pub state: String,
}

/// Sync between the Context folders and a Cloud Provider, running until this
/// object is released. Releasing it cancels a step that is running. Nothing
/// runs while the app is in the background.
pub struct CloudSync {
    sync_loop: SyncLoop,
}

impl CloudSync {
    /// Starts Syncing the Drawings in `drawings_directory` with the WebDAV
    /// server, remembering what was Synced in `state_directory`, which must be
    /// outside the Drawings folder. Contacts nobody before returning, so it
    /// works offline; the first step runs at once.
    pub fn start_webdav(
        url: &str,
        username: &str,
        password: &str,
        directories: SyncDirectories,
        transport: Arc<dyn HttpTransport>,
        observer: Arc<dyn SyncObserver>,
    ) -> Result<Self, SyncStartError> {
        let storages = folders::open_storages(|folder| {
            webdav_storage(url, username, password, folder, &transport)
        })?;
        Self::start_contexts(directories, storages, observer)
    }

    /// Starts Syncing like `start_webdav`, with the `penta` folder
    /// that `connect_icloud_drive` returned. The client must have access to it
    /// (security scope) as long as this object lives.
    pub fn start_icloud_drive(
        folder: &str,
        downloader: Arc<dyn Downloader>,
        directories: SyncDirectories,
        observer: Arc<dyn SyncObserver>,
    ) -> Result<Self, SyncStartError> {
        let storages = folders::open_storages(|context| {
            Ok(icloud_storage(folder, context, downloader.clone())?)
        })?;
        Self::start_contexts(directories, storages, observer)
    }

    /// Starts Syncing like `start_webdav`, with `My Drive/penta` of
    /// the Google account that `GoogleDriveSignIn::finish` returned the
    /// `refresh_token` of.
    pub fn start_google_drive(
        client_id: &str,
        refresh_token: &str,
        tokens: Arc<dyn TokenObserver>,
        transport: Arc<dyn HttpTransport>,
        directories: SyncDirectories,
        observer: Arc<dyn SyncObserver>,
    ) -> Result<Self, SyncStartError> {
        let storages = folders::open_storages(|folder| {
            Ok(google_drive_storage(
                client_id,
                refresh_token,
                folder,
                tokens.clone(),
                &transport,
            ))
        })?;
        Self::start_contexts(directories, storages, observer)
    }

    /// Starts Syncing like `start_webdav`, with `Apps/penta` of the
    /// OneDrive account that `OneDriveSignIn::finish` returned the
    /// `refresh_token` of.
    pub fn start_one_drive(
        client_id: &str,
        refresh_token: &str,
        tokens: Arc<dyn TokenObserver>,
        transport: Arc<dyn HttpTransport>,
        directories: SyncDirectories,
        observer: Arc<dyn SyncObserver>,
    ) -> Result<Self, SyncStartError> {
        let storages = folders::open_storages(|folder| {
            Ok(one_drive_storage(
                client_id,
                refresh_token,
                folder,
                tokens.clone(),
                &transport,
            ))
        })?;
        Self::start_contexts(directories, storages, observer)
    }

    /// The app came to the front: Sync at once.
    pub fn came_to_front(&self) {
        self.sync_loop.came_to_front();
    }

    /// The app went to the background: nothing runs until it is back.
    pub fn went_to_background(&self) {
        self.sync_loop.went_to_background();
    }

    /// A Drawing changed on this Device: Sync a few seconds after the last
    /// change.
    pub fn local_change(&self) {
        self.sync_loop.local_change();
    }

    /// The Device lost its connection or has it back. Offline nothing runs;
    /// back online Syncs at once.
    pub fn set_online(&self, online: bool) {
        self.sync_loop.set_online(online);
    }

    /// The user Reconnected with new credentials: Sync resumes where it
    /// stopped. If the server rejects them too, the status is `AccessLost`
    /// again.
    pub fn reconnect_one_drive(
        &self,
        client_id: &str,
        refresh_token: &str,
        tokens: Arc<dyn TokenObserver>,
        transport: Arc<dyn HttpTransport>,
    ) {
        let Ok(storages) = folders::open_storages(|folder| {
            Ok::<_, Infallible>(one_drive_storage(
                client_id,
                refresh_token,
                folder,
                tokens.clone(),
                &transport,
            ))
        });
        self.sync_loop.reconnect(storages);
    }

    /// Like `reconnect_one_drive`, for Google Drive.
    pub fn reconnect_google_drive(
        &self,
        client_id: &str,
        refresh_token: &str,
        tokens: Arc<dyn TokenObserver>,
        transport: Arc<dyn HttpTransport>,
    ) {
        let Ok(storages) = folders::open_storages(|folder| {
            Ok::<_, Infallible>(google_drive_storage(
                client_id,
                refresh_token,
                folder,
                tokens.clone(),
                &transport,
            ))
        });
        self.sync_loop.reconnect(storages);
    }

    /// Like `reconnect_one_drive`, for WebDAV.
    pub fn reconnect_webdav(
        &self,
        url: &str,
        username: &str,
        password: &str,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<(), SyncStartError> {
        let storages = folders::open_storages(|folder| {
            webdav_storage(url, username, password, folder, &transport)
        })?;
        self.sync_loop.reconnect(storages);
        Ok(())
    }
}

/// The storage of `context`'s folder on the WebDAV server, contacting nobody.
fn webdav_storage(
    url: &str,
    username: &str,
    password: &str,
    context: &str,
    transport: &Arc<dyn HttpTransport>,
) -> Result<Arc<dyn Storage>, SyncStartError> {
    let sender = Arc::new(TransportSender(transport.clone()));
    let storage = WebDavStorage::resume(url, username, password, context, sender)
        .map_err(|_| SyncStartError::NotHttps)?;
    Ok(Arc::new(storage))
}

impl CloudSync {
    /// Syncs every folder of `folders::FOLDERS`, each with its state in a folder
    /// of its own in the state root and its cloud folder.
    fn start_contexts(
        directories: SyncDirectories,
        storages: Vec<Arc<dyn Storage>>,
        observer: Arc<dyn SyncObserver>,
    ) -> Result<Self, SyncStartError> {
        let (root, state_root) = (Path::new(&directories.root), Path::new(&directories.state));
        let sync_folders = folders::FOLDERS
            .iter()
            .zip(storages)
            .map(|(folder, storage)| {
                let dir = root.join(folder.local);
                std::fs::create_dir_all(&dir).map_err(|_| SyncStartError::StateUnavailable)?;
                Ok(SyncFolder {
                    name: folder.cloud.into(),
                    dir,
                    state: SyncState::open(state_root.join(folder.state))
                        .map_err(|_| SyncStartError::StateUnavailable)?,
                    storage,
                    merge: (folder.merge)(),
                })
            })
            .collect::<Result<Vec<_>, SyncStartError>>()?;
        let sync_loop = SyncLoop::start(
            sync_folders,
            Timing::default(),
            Arc::new(ForeignObserver(observer)),
        );
        Ok(Self { sync_loop })
    }
}

/// Forgets what was Synced (Disconnect). Release the `CloudSync` first.
pub fn forget_sync_state(state_directory: &str) {
    let _ = SyncState::forget(state_directory.as_ref());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::{TransportAnswer, TransportError, TransportRequest};

    /// A transport that must not be used.
    struct Unreachable;

    impl HttpTransport for Unreachable {
        fn send(&self, _: TransportRequest) -> Result<TransportAnswer, TransportError> {
            panic!("sent a request");
        }
    }

    #[test]
    fn connecting_to_an_http_url_is_refused_before_any_request() {
        let result = connect_webdav("http://example.com", "u", "p", Arc::new(Unreachable));

        assert_eq!(result.unwrap_err(), ConnectError::NotHttps);
    }

    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    use std::sync::mpsc;
    use std::thread::{self, ThreadId};
    use std::time::Duration;

    struct NoDownloads;

    impl Downloader for NoDownloads {
        fn download(&self, _: String) {}
    }

    /// Reports the thread of each status it is told, then waits for `go`.
    struct Reports {
        threads: mpsc::Sender<ThreadId>,
        go: Mutex<mpsc::Receiver<()>>,
    }

    impl SyncObserver for Reports {
        fn changed(&self, _: folders::Context, _: Vec<String>) {}
        fn progress(&self, _: u32, _: u32) {}
        fn status(&self, _: Status) {
            self.threads.send(thread::current().id()).unwrap();
            let _ = self.go.lock().unwrap().recv();
        }
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("penta-cloud-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Syncs against a folder as iCloud Drive, so that a loop runs, with `observer`.
    fn start(name: &str, observer: Arc<dyn SyncObserver>) -> CloudSync {
        let dir = scratch(name);
        CloudSync::start_icloud_drive(
            dir.join("cloud").to_str().unwrap(),
            Arc::new(NoDownloads),
            SyncDirectories {
                root: dir.join("root").to_string_lossy().into_owned(),
                state: dir.join("state").to_string_lossy().into_owned(),
            },
            observer,
        )
        .unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn the_observer_is_called_from_the_loops_thread_and_stopping_waits_for_its_call() {
        let (threads, heard) = mpsc::channel();
        let (go, wait) = mpsc::channel();
        let sync = start(
            "stopping",
            Arc::new(Reports {
                threads,
                go: Mutex::new(wait),
            }),
        );

        // The first status comes from a thread of the loop, which then waits in the call.
        let caller = heard.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_ne!(caller, thread::current().id());

        // Stopping from another thread blocks until the call returns: no deadlock once it does.
        let stopped = Arc::new(AtomicBool::new(false));
        let stopper = {
            let stopped = Arc::clone(&stopped);
            thread::spawn(move || {
                drop(sync);
                stopped.store(true, SeqCst);
            })
        };
        thread::sleep(Duration::from_millis(100));
        assert!(!stopped.load(SeqCst), "stopped while a call was running");
        drop(go);
        stopper.join().unwrap();
        assert!(stopped.load(SeqCst));
    }

    /// Stops the Sync it is told of from within its own call.
    struct Stops(Mutex<Option<CloudSync>>, AtomicBool);

    impl SyncObserver for Stops {
        fn changed(&self, _: folders::Context, _: Vec<String>) {}
        fn progress(&self, _: u32, _: u32) {}
        fn status(&self, _: Status) {
            drop(self.0.lock().unwrap().take());
            self.1.store(true, SeqCst);
        }
    }

    #[test]
    fn a_call_of_the_observer_can_stop_sync() {
        let observer = Arc::new(Stops(Mutex::new(None), AtomicBool::new(false)));
        let mut slot = observer.0.lock().unwrap();
        *slot = Some(start("self-stop", observer.clone()));
        drop(slot);

        for _ in 0..1000 {
            if observer.1.load(SeqCst) {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("Sync was not stopped");
    }
}
