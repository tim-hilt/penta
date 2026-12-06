//! Cloud Sync of the wasm exports (ADR-0016), mirroring `crates/bindings/src/cloud.rs`:
//! the WebDAV protocol, Sync folders, the Sync step and its schedule.

use std::io;
use std::sync::Arc;
use wasm_bindgen::prelude::*;

use penta_cloud::ConnectError;
use penta_cloud::webdav_protocol::{Exchange, HttpAnswer, HttpRequest, Turn, WebDav};

/// A request for the client to send with `fetch`.
#[wasm_bindgen]
pub struct DavRequest(HttpRequest);

#[wasm_bindgen]
impl DavRequest {
    /// `PROPFIND`, `GET`, `PUT`, `MKCOL`, `MOVE` or `DELETE`.
    #[wasm_bindgen(getter)]
    pub fn method(&self) -> String {
        self.0.method.to_owned()
    }

    #[wasm_bindgen(getter)]
    pub fn url(&self) -> String {
        self.0.url.clone()
    }

    /// Name, value, name, value, …
    #[wasm_bindgen(getter)]
    pub fn headers(&self) -> Vec<String> {
        self.0
            .headers
            .iter()
            .flat_map(|(name, value)| [(*name).to_owned(), value.clone()])
            .collect()
    }

    #[wasm_bindgen(getter)]
    pub fn body(&self) -> Vec<u8> {
        self.0.body.clone()
    }
}

/// How an operation ended.
#[wasm_bindgen]
#[derive(Default)]
pub struct DavOutcome {
    error: Option<&'static str>,
    message: String,
    data: Option<Vec<u8>>,
    names: Vec<String>,
    markers: Vec<String>,
}

#[wasm_bindgen]
impl DavOutcome {
    /// Nothing if it worked; else one of `wrongCredentials`, `unreachable`,
    /// `notHttps`, `notWebDav` (connecting), `accessLost`, `full`, `offline`
    /// (the request could not be sent) or `failed`.
    #[wasm_bindgen(getter)]
    pub fn error(&self) -> Option<String> {
        self.error.map(str::to_owned)
    }

    #[wasm_bindgen(getter)]
    pub fn message(&self) -> String {
        self.message.clone()
    }

    /// The content of a `get`; nothing if there is no such blob.
    #[wasm_bindgen(getter)]
    pub fn data(&self) -> Option<Vec<u8>> {
        self.data.clone()
    }

    /// The names of the blobs a `list` found.
    #[wasm_bindgen(getter)]
    pub fn names(&self) -> Vec<String> {
        self.names.clone()
    }

    /// Their markers, in the order of `names`.
    #[wasm_bindgen(getter)]
    pub fn markers(&self) -> Vec<String> {
        self.markers.clone()
    }
}

impl DavOutcome {
    fn failure(error: &io::Error) -> Self {
        use io::ErrorKind::*;
        Self {
            error: Some(match error.kind() {
                PermissionDenied => "accessLost",
                StorageFull => "full",
                NotConnected => "offline",
                _ => "failed",
            }),
            message: error.to_string(),
            ..Self::default()
        }
    }

    fn of<T>(result: io::Result<T>, success: impl FnOnce(T, &mut Self)) -> Self {
        match result {
            Ok(value) => {
                let mut outcome = Self::default();
                success(value, &mut outcome);
                outcome
            }
            Err(error) => Self::failure(&error),
        }
    }

    fn connect(result: Result<(), ConnectError>) -> Self {
        match result {
            Ok(()) => Self::default(),
            Err(error) => Self {
                error: Some(match error {
                    ConnectError::WrongCredentials => "wrongCredentials",
                    ConnectError::NotHttps => "notHttps",
                    ConnectError::NotWebDav => "notWebDav",
                    _ => "unreachable",
                }),
                message: error.to_string(),
                ..Self::default()
            },
        }
    }
}

/// One operation of the protocol, answered request by request.
trait Operation {
    fn start(&mut self) -> HttpRequest;
    fn answer(&mut self, answer: HttpAnswer) -> Turn<DavOutcome>;
    fn failed(&mut self) -> DavOutcome;
}

struct Mapped<E: Exchange> {
    exchange: E,
    outcome: fn(E::Output) -> DavOutcome,
}

impl<E: Exchange> Operation for Mapped<E> {
    fn start(&mut self) -> HttpRequest {
        self.exchange.start()
    }

    fn answer(&mut self, answer: HttpAnswer) -> Turn<DavOutcome> {
        match self.exchange.answer(answer) {
            Turn::Send(request) => Turn::Send(request),
            Turn::Done(result) => Turn::Done((self.outcome)(result)),
        }
    }

    fn failed(&mut self) -> DavOutcome {
        let error = io::Error::new(io::ErrorKind::NotConnected, "the request was not sent");
        (self.outcome)(self.exchange.failed(error))
    }
}

/// One operation against the server: `start` gives the first request,
/// `answer` the next one until it gives none, `failed` ends it when a request
/// could not be sent, and `outcome` says how it ended.
#[wasm_bindgen]
pub struct DavExchange {
    operation: Box<dyn Operation>,
    outcome: Option<DavOutcome>,
}

#[wasm_bindgen]
impl DavExchange {
    pub fn start(&mut self) -> DavRequest {
        DavRequest(self.operation.start())
    }

    /// The next request, or nothing when the operation is over.
    pub fn answer(&mut self, status: u16, body: Vec<u8>) -> Option<DavRequest> {
        match self.operation.answer(HttpAnswer { status, body }) {
            Turn::Send(request) => Some(DavRequest(request)),
            Turn::Done(outcome) => {
                self.outcome = Some(outcome);
                None
            }
        }
    }

    pub fn failed(&mut self) {
        self.outcome = Some(self.operation.failed());
    }

    /// How the operation ended; call it once it is over.
    pub fn outcome(&mut self) -> DavOutcome {
        self.outcome.take().expect("the operation is over")
    }
}

impl DavExchange {
    fn new<E: Exchange + 'static>(exchange: E, outcome: fn(E::Output) -> DavOutcome) -> Self {
        Self {
            operation: Box::new(Mapped { exchange, outcome }),
            outcome: None,
        }
    }
}

/// The requests for one cloud folder of a WebDAV server.
#[wasm_bindgen]
pub struct WebDavProtocol(WebDav);

/// One Sync folder, from `syncFolders`, in the order a step Syncs them.
#[wasm_bindgen]
pub struct SyncFolder {
    cloud: &'static str,
    local: &'static str,
    state: &'static str,
    tells: &'static [penta_cloud::folders::Context],
    protocol: Option<WebDavProtocol>,
    run: Option<SyncRun>,
}

#[wasm_bindgen]
impl SyncFolder {
    /// The `penta/<name>` folder on the server. Folders may share one.
    #[wasm_bindgen(getter)]
    pub fn cloud(&self) -> String {
        self.cloud.to_owned()
    }

    /// Where its files sit, relative to the local root.
    #[wasm_bindgen(getter)]
    pub fn local(&self) -> String {
        self.local.to_owned()
    }

    /// The name of what Sync remembers of it.
    #[wasm_bindgen(getter)]
    pub fn state(&self) -> String {
        self.state.to_owned()
    }

    /// The Contexts that hear about its changes: `drawings`, `books`,
    /// `bookmarks`, `tasks`, `notes` or `themes`.
    #[wasm_bindgen(getter)]
    pub fn tells(&self) -> Vec<String> {
        self.tells
            .iter()
            .map(|c| context_name(*c).to_owned())
            .collect()
    }

    /// Its requests. Hands them over once; free them when done.
    #[wasm_bindgen(js_name = takeProtocol)]
    pub fn take_protocol(&mut self) -> Option<WebDavProtocol> {
        self.protocol.take()
    }

    /// Its Sync step. Hands it over once; free it when done.
    #[wasm_bindgen(js_name = takeRun)]
    pub fn take_run(&mut self) -> Option<SyncRun> {
        self.run.take()
    }
}

fn context_name(context: penta_cloud::folders::Context) -> &'static str {
    use penta_cloud::folders::Context as C;
    match context {
        C::Drawings => "drawings",
        C::Books => "books",
        C::Bookmarks => "bookmarks",
        C::Tasks => "tasks",
        C::Notes => "notes",
        C::Themes => "themes",
    }
}

/// Every Sync folder of a server, in the order a step Syncs them, each with
/// its requests and a step starting at `nowMs` (milliseconds since the epoch).
/// Throws `notHttps` for a URL that is not https. Free them when done.
#[wasm_bindgen(js_name = syncFolders)]
pub fn sync_folders(
    url: &str,
    username: &str,
    password: &str,
    now_ms: f64,
) -> Result<Vec<SyncFolder>, JsError> {
    penta_cloud::folders::FOLDERS
        .iter()
        .map(|folder| {
            let protocol = WebDav::new(url, username, password, folder.cloud)
                .map_err(|_| JsError::new("notHttps"))?;
            Ok(SyncFolder {
                cloud: folder.cloud,
                local: folder.local,
                state: folder.state,
                tells: folder.tells,
                protocol: Some(WebDavProtocol(protocol)),
                run: Some(SyncRun::with_merge(now_ms, (folder.merge)())),
            })
        })
        .collect()
}

#[wasm_bindgen]
impl WebDavProtocol {
    /// Checks the server and makes its `penta/<folder>` folder.
    pub fn connect(&self) -> DavExchange {
        DavExchange::new(self.0.connect(), DavOutcome::connect)
    }

    pub fn list(&self) -> DavExchange {
        DavExchange::new(self.0.list(), |result| {
            DavOutcome::of(result, |blobs, outcome| {
                (outcome.names, outcome.markers) =
                    blobs.into_iter().map(|b| (b.name, b.marker)).unzip();
            })
        })
    }

    pub fn get(&self, name: &str) -> DavExchange {
        DavExchange::new(self.0.get(name), |result| {
            DavOutcome::of(result, |data, outcome| outcome.data = data)
        })
    }

    pub fn delete(&self, name: &str) -> DavExchange {
        DavExchange::new(self.0.delete(name), |result| {
            DavOutcome::of(result, |(), _| {})
        })
    }

    /// `temp` is a name no other upload uses; `incomingExists` says the
    /// folder for uploads is known to be there.
    pub fn put(&self, name: &str, temp: &str, data: Vec<u8>, incoming_exists: bool) -> DavExchange {
        DavExchange::new(self.0.put(name, temp, data, incoming_exists), |result| {
            DavOutcome::of(result, |(), _| {})
        })
    }
}

// ---- The Sync step and its schedule (ADR-0016) ----

use penta_cloud::step::{LocalFile, Marks, Synced};
use penta_cloud::{Blob, Next, Request, Response, Schedule, Status, StepOutcome, SyncStep, Timing};
use std::time::Duration;

/// What a Sync step asks the client to do; `kind` says which request it is
/// and the other fields are the ones it uses (the others stay empty).
///
/// Kinds: `listCloud`, `listLocal`, `readLocal` (file), `readMarks` (file),
/// `readSynced` (file), `listSynced`, `writeSynced` (file, bytes, marker),
/// `writeStamp` (file, stamp), `forgetSynced` (file), `download` (file),
/// `upload` (file, bytes), `deleteCloud` (file), `writeLocal` (file, bytes,
/// expected: none means only if absent), `renameLocal` (file, to, expected)
/// and `deleteLocal` (file, expected). Names are file names.
#[wasm_bindgen(getter_with_clone)]
pub struct SyncRequest {
    pub kind: String,
    pub file: String,
    pub to: String,
    pub bytes: Vec<u8>,
    pub expected: Option<Vec<u8>>,
    pub marker: String,
    pub stamp: String,
}

impl SyncRequest {
    fn of(kind: &str) -> Self {
        Self {
            kind: kind.to_owned(),
            file: String::new(),
            to: String::new(),
            bytes: Vec::new(),
            expected: None,
            marker: String::new(),
            stamp: String::new(),
        }
    }

    fn from(request: Request) -> Self {
        match request {
            Request::ListCloud => Self::of("listCloud"),
            Request::ListLocal => Self::of("listLocal"),
            Request::ListSynced => Self::of("listSynced"),
            Request::ReadLocal { file } => Self {
                file,
                ..Self::of("readLocal")
            },
            Request::ReadMarks { file } => Self {
                file,
                ..Self::of("readMarks")
            },
            Request::ReadSynced { file } => Self {
                file,
                ..Self::of("readSynced")
            },
            Request::WriteSynced {
                file,
                bytes,
                marker,
            } => Self {
                file,
                bytes,
                marker,
                ..Self::of("writeSynced")
            },
            Request::WriteStamp { file, stamp } => Self {
                file,
                stamp,
                ..Self::of("writeStamp")
            },
            Request::ForgetSynced { file } => Self {
                file,
                ..Self::of("forgetSynced")
            },
            Request::Download { file } => Self {
                file,
                ..Self::of("download")
            },
            Request::Upload { file, bytes } => Self {
                file,
                bytes,
                ..Self::of("upload")
            },
            Request::DeleteCloud { file } => Self {
                file,
                ..Self::of("deleteCloud")
            },
            Request::WriteLocal {
                file,
                bytes,
                expected,
            } => Self {
                file,
                bytes,
                expected,
                ..Self::of("writeLocal")
            },
            Request::RenameLocal { from, to, expected } => Self {
                file: from,
                to,
                expected: Some(expected),
                ..Self::of("renameLocal")
            },
            Request::DeleteLocal { file, expected } => Self {
                file,
                expected: Some(expected),
                ..Self::of("deleteLocal")
            },
        }
    }
}

/// How far a step is through the Drawings it transfers.
#[wasm_bindgen]
pub struct SyncProgress {
    #[wasm_bindgen(readonly)]
    pub done: u32,
    #[wasm_bindgen(readonly)]
    pub total: u32,
}

/// How a step ended.
#[wasm_bindgen(getter_with_clone)]
pub struct SyncOutcome {
    /// The Drawings whose local file the step wrote or deleted (a rename as
    /// the old and the new name), as file names.
    pub changed: Vec<String>,
    /// The first thing that went wrong, if anything did.
    pub error: Option<String>,
    #[wasm_bindgen(js_name = accessLost)]
    pub access_lost: bool,
    #[wasm_bindgen(js_name = storageFull)]
    pub storage_full: bool,
    /// What the user is told: `upToDate`, `offline`, `accessLost` or `full`.
    pub status: String,
}

fn status_name(status: Status) -> &'static str {
    match status {
        Status::UpToDate => "upToDate",
        Status::Syncing => "syncing",
        Status::Offline => "offline",
        Status::AccessLost => "accessLost",
        Status::Full => "full",
    }
}

/// One Sync step: `start` gives its first request, each `answer…` hands back
/// the result of the last one and gives the next, until there is none and
/// `outcome` says what the step did. A failed request is told with `fail`.
#[wasm_bindgen]
pub struct SyncRun {
    step: SyncStep,
    outcome: Option<StepOutcome>,
}

#[wasm_bindgen]
impl SyncRun {
    pub fn start(&mut self) -> Option<SyncRequest> {
        self.advance(None)
    }

    /// The blobs of the cloud folder: names and markers in the same order.
    #[wasm_bindgen(js_name = answerCloud)]
    pub fn answer_cloud(
        &mut self,
        names: Vec<String>,
        markers: Vec<String>,
    ) -> Option<SyncRequest> {
        let blobs = names
            .into_iter()
            .zip(markers)
            .map(|(name, marker)| Blob { name, marker })
            .collect();
        self.advance(Some(Ok(Response::Cloud(blobs))))
    }

    /// The local Drawings: file names, stamps and modification times (ms) in
    /// the same order.
    #[wasm_bindgen(js_name = answerLocal)]
    pub fn answer_local(
        &mut self,
        files: Vec<String>,
        stamps: Vec<String>,
        mtimes: Vec<f64>,
    ) -> Option<SyncRequest> {
        let local = files
            .into_iter()
            .zip(stamps)
            .zip(mtimes)
            .map(|((file, stamp), mtime)| LocalFile {
                file,
                stamp,
                mtime_ms: mtime as u64,
            })
            .collect();
        self.advance(Some(Ok(Response::Local(local))))
    }

    #[wasm_bindgen(js_name = answerNames)]
    pub fn answer_names(&mut self, names: Vec<String>) -> Option<SyncRequest> {
        self.advance(Some(Ok(Response::Names(names))))
    }

    /// For reads and downloads: none if there is nothing.
    #[wasm_bindgen(js_name = answerBytes)]
    pub fn answer_bytes(&mut self, bytes: Option<Vec<u8>>) -> Option<SyncRequest> {
        self.advance(Some(Ok(Response::Bytes(bytes))))
    }

    #[wasm_bindgen(js_name = answerMarks)]
    pub fn answer_marks(
        &mut self,
        marker: Option<String>,
        stamp: Option<String>,
    ) -> Option<SyncRequest> {
        self.advance(Some(Ok(Response::Marks(Marks { marker, stamp }))))
    }

    /// The remembered bytes with their marker; none unless both are there.
    #[wasm_bindgen(js_name = answerSynced)]
    pub fn answer_synced(
        &mut self,
        bytes: Option<Vec<u8>>,
        marker: Option<String>,
    ) -> Option<SyncRequest> {
        let synced = bytes
            .zip(marker)
            .map(|(bytes, marker)| Synced { bytes, marker });
        self.advance(Some(Ok(Response::Synced(synced))))
    }

    /// Whether a guarded write, rename or delete took place.
    #[wasm_bindgen(js_name = answerHappened)]
    pub fn answer_happened(&mut self, happened: bool) -> Option<SyncRequest> {
        self.advance(Some(Ok(Response::Happened(happened))))
    }

    #[wasm_bindgen(js_name = answerDone)]
    pub fn answer_done(&mut self) -> Option<SyncRequest> {
        self.advance(Some(Ok(Response::Done)))
    }

    /// The request failed: `accessLost` (rejected credentials), `full` (no
    /// space) or anything else, which reads as being offline.
    pub fn fail(&mut self, reason: &str, message: &str) -> Option<SyncRequest> {
        let kind = match reason {
            "accessLost" => io::ErrorKind::PermissionDenied,
            "full" => io::ErrorKind::StorageFull,
            _ => io::ErrorKind::NotConnected,
        };
        self.advance(Some(Err(io::Error::new(kind, message.to_owned()))))
    }

    /// How far the transfers are, once their number is known.
    pub fn progress(&self) -> Option<SyncProgress> {
        self.step.progress().map(|p| SyncProgress {
            done: p.done,
            total: p.total,
        })
    }

    /// How the step ended; call it once there is no next request.
    pub fn outcome(&mut self) -> SyncOutcome {
        let outcome = self.outcome.take().expect("the step is over");
        SyncOutcome {
            status: status_name(Status::after(&outcome)).to_owned(),
            changed: outcome.changed,
            error: outcome.error.map(|e| e.to_string()),
            access_lost: outcome.access_lost,
            storage_full: outcome.storage_full,
        }
    }
}

impl SyncRun {
    fn with_merge(now_ms: f64, merge: Arc<dyn penta_cloud::Merge>) -> SyncRun {
        SyncRun {
            step: SyncStep::new(now_ms as u64, merge),
            outcome: None,
        }
    }

    fn advance(&mut self, reply: Option<io::Result<Response>>) -> Option<SyncRequest> {
        match self.step.resume(reply) {
            Next::Request(request) => Some(SyncRequest::from(request)),
            Next::Done(outcome) => {
                self.outcome = Some(outcome);
                None
            }
        }
    }
}

/// When Sync steps run (default timing: a step 3 s after the last change, a
/// poll every 10 s while in front). Times are milliseconds on any clock the
/// client keeps to.
#[wasm_bindgen]
pub struct SyncSchedule(Schedule);

#[wasm_bindgen]
impl SyncSchedule {
    /// In front, with a step due at once.
    #[wasm_bindgen(constructor)]
    pub fn new(now: f64) -> SyncSchedule {
        SyncSchedule(Schedule::new(Timing::default(), ms(now)))
    }

    #[wasm_bindgen(js_name = cameToFront)]
    pub fn came_to_front(&mut self, now: f64) {
        self.0.came_to_front(ms(now));
    }

    #[wasm_bindgen(js_name = wentToBackground)]
    pub fn went_to_background(&mut self) {
        self.0.went_to_background();
    }

    #[wasm_bindgen(js_name = localChange)]
    pub fn local_change(&mut self, now: f64) {
        self.0.local_change(ms(now));
    }

    #[wasm_bindgen(js_name = setOnline)]
    pub fn set_online(&mut self, online: bool, now: f64) {
        self.0.set_online(online, ms(now));
    }

    #[wasm_bindgen(js_name = accessLost)]
    pub fn access_lost(&mut self) {
        self.0.access_lost();
    }

    pub fn reconnected(&mut self, now: f64) {
        self.0.reconnected(ms(now));
    }

    /// Milliseconds until the next step; none if there won't be one.
    pub fn wait(&self, now: f64) -> Option<f64> {
        self.0.wait(ms(now)).map(|d| d.as_millis() as f64)
    }

    /// Whether a step runs now; if so the schedule counts it as running.
    #[wasm_bindgen(js_name = takeDue)]
    pub fn take_due(&mut self, now: f64) -> bool {
        self.0.take_due(ms(now))
    }

    #[wasm_bindgen(js_name = stepEnded)]
    pub fn step_ended(&mut self, now: f64, succeeded: bool) {
        self.0.step_ended(ms(now), succeeded);
    }
}

fn ms(millis: f64) -> Duration {
    Duration::from_millis(millis.max(0.0) as u64)
}
