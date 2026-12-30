//! Cloud Sync of the web exports (`interface/cloud.bind`, ADR-0016), mirroring
//! `crates/bindings/src/cloud.rs`: the WebDAV protocol, Sync folders, the Sync step and its
//! schedule. Objects work on `&self`, so what changes sits behind a `Mutex`, never held while the
//! client runs.

use std::io;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use penta_cloud::step::{LocalFile, Marks, Synced};
use penta_cloud::webdav_protocol::{Body, Exchange, HttpAnswer, HttpRequest, Turn, WebDav};
use penta_cloud::{
    Blob, ConnectError, Next, Progress, Request, Response, Round, Schedule, Status, StepOutcome,
    SyncStep, Timing,
};

/// Locks `state`; a panic ends the app, so no lock is ever poisoned.
fn lock<T>(state: &Mutex<T>) -> MutexGuard<'_, T> {
    state.lock().expect("nothing panics while holding the lock")
}

/// A request for the client to send with `fetch`. Its body stays in the exchange.
pub struct DavRequest {
    pub method: String,
    pub url: String,
    /// Name, value, name, value, …
    pub headers: Vec<String>,
}

/// How an operation ended.
#[derive(Default)]
pub struct DavOutcome {
    pub error: Option<String>,
    pub message: String,
    pub names: Vec<String>,
    pub markers: Vec<String>,
    pub folder_missing: bool,
}

/// An [`DavOutcome`] and the content of a `get`, which the client takes apart.
#[derive(Default)]
struct Ended {
    outcome: DavOutcome,
    data: Option<Vec<u8>>,
}

impl Ended {
    fn failure(error: &io::Error) -> Self {
        use io::ErrorKind::*;
        Self {
            outcome: DavOutcome {
                error: Some(
                    match error.kind() {
                        PermissionDenied => "accessLost",
                        StorageFull => "full",
                        NotConnected => "offline",
                        _ => "failed",
                    }
                    .to_owned(),
                ),
                message: error.to_string(),
                ..DavOutcome::default()
            },
            data: None,
        }
    }

    fn of<T>(result: io::Result<T>, success: impl FnOnce(T, &mut Self)) -> Self {
        match result {
            Ok(value) => {
                let mut ended = Self::default();
                success(value, &mut ended);
                ended
            }
            Err(error) => Self::failure(&error),
        }
    }

    fn connect(result: Result<(), ConnectError>) -> Self {
        let Err(error) = result else {
            return Self::default();
        };
        let name = match error {
            ConnectError::WrongCredentials => "wrongCredentials",
            ConnectError::NotHttps => "notHttps",
            ConnectError::NotWebDav => "notWebDav",
            _ => "unreachable",
        };
        Self {
            outcome: DavOutcome {
                error: Some(name.to_owned()),
                message: error.to_string(),
                ..DavOutcome::default()
            },
            data: None,
        }
    }
}

/// One operation of the protocol, answered request by request.
trait Operation: Send {
    fn start(&mut self) -> HttpRequest;
    fn answer(&mut self, answer: HttpAnswer) -> Turn<Ended>;
    fn failed(&mut self) -> Ended;
}

struct Mapped<E: Exchange> {
    exchange: E,
    ended: fn(E::Output) -> Ended,
}

impl<E: Exchange + Send> Operation for Mapped<E>
where
    E::Output: Send,
{
    fn start(&mut self) -> HttpRequest {
        self.exchange.start()
    }

    fn answer(&mut self, answer: HttpAnswer) -> Turn<Ended> {
        match self.exchange.answer(answer) {
            Turn::Send(request) => Turn::Send(request),
            Turn::Done(result) => Turn::Done((self.ended)(result)),
        }
    }

    fn failed(&mut self) -> Ended {
        let error = io::Error::new(io::ErrorKind::NotConnected, "the request was not sent");
        (self.ended)(self.exchange.failed(error))
    }
}

/// One operation against the server, see `interface/cloud.bind`.
pub struct DavExchange(Mutex<Exchanging>);

struct Exchanging {
    operation: Box<dyn Operation>,
    /// The body of the request last given.
    body: Vec<u8>,
    outcome: Option<DavOutcome>,
    data: Option<Vec<u8>>,
}

impl Exchanging {
    fn give(&mut self, request: HttpRequest) -> DavRequest {
        self.body = request.body;
        DavRequest {
            method: request.method.to_owned(),
            url: request.url,
            headers: (request.headers.into_iter())
                .flat_map(|(name, value)| [name.to_owned(), value])
                .collect(),
        }
    }

    fn end(&mut self, ended: Ended) {
        self.outcome = Some(ended.outcome);
        self.data = ended.data;
    }
}

impl DavExchange {
    fn new<E: Exchange + Send + 'static>(exchange: E, ended: fn(E::Output) -> Ended) -> Arc<Self>
    where
        E::Output: Send,
    {
        Arc::new(Self(Mutex::new(Exchanging {
            operation: Box::new(Mapped { exchange, ended }),
            body: Vec::new(),
            outcome: None,
            data: None,
        })))
    }

    pub fn start(&self) -> DavRequest {
        let mut exchanging = lock(&self.0);
        let request = exchanging.operation.start();
        exchanging.give(request)
    }

    pub fn answer(&self, status: u16, body: &[u8]) -> Option<DavRequest> {
        let mut exchanging = lock(&self.0);
        match (exchanging.operation).answer(HttpAnswer::new(status, body.to_vec())) {
            Turn::Send(request) => Some(exchanging.give(request)),
            Turn::Done(ended) => {
                exchanging.end(ended);
                None
            }
        }
    }

    pub fn failed(&self) {
        let mut exchanging = lock(&self.0);
        let ended = exchanging.operation.failed();
        exchanging.end(ended);
    }

    pub fn take_body(&self) -> Vec<u8> {
        std::mem::take(&mut lock(&self.0).body)
    }

    pub fn outcome(&self) -> DavOutcome {
        lock(&self.0).outcome.take().expect("the operation is over")
    }

    pub fn take_data(&self) -> Option<Vec<u8>> {
        lock(&self.0).data.take()
    }
}

/// The requests for one cloud folder of a WebDAV server.
pub struct WebDavProtocol(WebDav);

impl WebDavProtocol {
    pub fn connect(&self) -> Arc<DavExchange> {
        DavExchange::new(self.0.connect(), Ended::connect)
    }

    pub fn list(&self) -> Arc<DavExchange> {
        DavExchange::new(self.0.list(), |result| {
            Ended::of(result, |blobs, ended| {
                ended.outcome.folder_missing = blobs.is_none();
                let blobs = blobs.unwrap_or_default();
                (ended.outcome.names, ended.outcome.markers) =
                    blobs.into_iter().map(|b| (b.name, b.marker)).unzip();
            })
        })
    }

    pub fn fetch(&self, name: &str) -> Arc<DavExchange> {
        DavExchange::new(self.0.get(name), |result| {
            // The whole body is read here: the client takes it in one piece.
            let result = result.and_then(|body| body.map(Body::into_bytes).transpose());
            Ended::of(result, |data, ended| ended.data = data)
        })
    }

    pub fn delete(&self, name: &str) -> Arc<DavExchange> {
        DavExchange::new(self.0.delete(name), |result| Ended::of(result, |(), _| {}))
    }

    pub fn put(
        &self,
        name: &str,
        temp: &str,
        data: &[u8],
        incoming_exists: bool,
    ) -> Arc<DavExchange> {
        let exchange = self.0.put(name, temp, data.to_vec(), incoming_exists);
        DavExchange::new(exchange, |result| Ended::of(result, |(), _| {}))
    }
}

/// One Sync folder, see `interface/cloud.bind`.
pub struct SyncFolder {
    pub cloud: String,
    pub local: String,
    pub state: String,
    pub tells: Vec<String>,
    pub dav: Arc<WebDavProtocol>,
    pub run: Arc<SyncRun>,
}

fn context_name(context: penta_cloud::folders::Context) -> &'static str {
    use penta_cloud::folders::Context as C;
    match context {
        C::Drawings => "drawings",
        C::Books => "books",
        C::Bookmarks => "bookmarks",
        C::Tasks => "tasks",
        C::Notes => "notes",
    }
}

pub fn sync_folders(
    url: &str,
    username: &str,
    password: &str,
    now_ms: f64,
) -> Result<Vec<SyncFolder>, ConnectError> {
    penta_cloud::folders::FOLDERS
        .iter()
        .map(|folder| {
            let protocol = WebDav::new(url, username, password, folder.cloud)?;
            Ok(SyncFolder {
                cloud: folder.cloud.to_owned(),
                local: folder.local.to_owned(),
                state: folder.state.to_owned(),
                tells: (folder.tells.iter())
                    .map(|context| context_name(*context).to_owned())
                    .collect(),
                dav: Arc::new(WebDavProtocol(protocol)),
                run: Arc::new(SyncRun::new(now_ms, (folder.merge)())),
            })
        })
        .collect()
}

/// What a Sync step asks the client to do, see `interface/cloud.bind`.
pub struct SyncRequest {
    pub kind: String,
    pub file: String,
    pub to: String,
    pub marker: String,
    pub stamp: String,
}

/// What a [`SyncRequest`] carries besides text, kept for the client to take.
#[derive(Default)]
struct Payload {
    bytes: Vec<u8>,
    expected: Option<Vec<u8>>,
}

impl SyncRequest {
    fn of(kind: &str) -> Self {
        Self {
            kind: kind.to_owned(),
            file: String::new(),
            to: String::new(),
            marker: String::new(),
            stamp: String::new(),
        }
    }

    /// The request for the client, and its bytes.
    fn split(request: Request) -> (Self, Payload) {
        let named = |kind, file| Self {
            file,
            ..Self::of(kind)
        };
        let plain = Payload::default();
        match request {
            Request::ListCloud => (Self::of("listCloud"), plain),
            Request::ListLocal => (Self::of("listLocal"), plain),
            Request::ListSynced => (Self::of("listSynced"), plain),
            Request::ReadLocal { file } => (named("readLocal", file), plain),
            Request::ReadMarks { file } => (named("readMarks", file), plain),
            Request::ReadSynced { file } => (named("readSynced", file), plain),
            Request::WriteSynced {
                file,
                bytes,
                marker,
            } => (
                Self {
                    marker,
                    ..named("writeSynced", file)
                },
                Payload {
                    bytes,
                    expected: None,
                },
            ),
            Request::WriteStamp { file, stamp } => (
                Self {
                    stamp,
                    ..named("writeStamp", file)
                },
                plain,
            ),
            Request::ForgetCloudFolder => (Self::of("forgetCloudFolder"), plain),
            Request::ForgetSynced { file } => (named("forgetSynced", file), plain),
            Request::Download { file } => (named("download", file), plain),
            Request::Upload { file, bytes } => (
                named("upload", file),
                Payload {
                    bytes,
                    expected: None,
                },
            ),
            Request::DeleteCloud { file } => (named("deleteCloud", file), plain),
            Request::WriteLocal {
                file,
                bytes,
                expected,
            } => (named("writeLocal", file), Payload { bytes, expected }),
            Request::RenameLocal { from, to, expected } => (
                Self {
                    to,
                    ..named("renameLocal", from)
                },
                Payload {
                    bytes: Vec::new(),
                    expected: Some(expected),
                },
            ),
            Request::DeleteLocal { file, expected } => (
                named("deleteLocal", file),
                Payload {
                    bytes: Vec::new(),
                    expected: Some(expected),
                },
            ),
        }
    }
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

/// One Sync step, see `interface/cloud.bind`.
pub struct SyncRun(Mutex<Running>);

struct Running {
    step: SyncStep,
    outcome: Option<StepOutcome>,
    /// What the request last given carries besides text.
    payload: Payload,
}

impl SyncRun {
    fn new(now_ms: f64, merge: Arc<dyn penta_cloud::Merge>) -> Self {
        Self(Mutex::new(Running {
            step: SyncStep::new(now_ms as u64, merge),
            outcome: None,
            payload: Payload::default(),
        }))
    }

    fn advance(&self, reply: Option<io::Result<Response>>) -> Option<SyncRequest> {
        let mut running = lock(&self.0);
        match running.step.resume(reply) {
            Next::Request(request) => {
                let (request, payload) = SyncRequest::split(request);
                running.payload = payload;
                Some(request)
            }
            Next::Done(outcome) => {
                running.outcome = Some(outcome);
                None
            }
        }
    }

    fn progress_of(&self) -> Option<Progress> {
        lock(&self.0).step.progress()
    }

    /// What the step did, once it is over; handed over once.
    fn take_outcome(&self) -> StepOutcome {
        lock(&self.0).outcome.take().unwrap_or_default()
    }

    pub fn start(&self) -> Option<SyncRequest> {
        self.advance(None)
    }

    pub fn answer_cloud(&self, names: Vec<&str>, markers: Vec<&str>) -> Option<SyncRequest> {
        let blobs = (names.into_iter().zip(markers))
            .map(|(name, marker)| Blob {
                name: name.to_owned(),
                marker: marker.to_owned(),
            })
            .collect();
        self.advance(Some(Ok(Response::Cloud(Some(blobs)))))
    }

    pub fn answer_no_cloud_folder(&self) -> Option<SyncRequest> {
        self.advance(Some(Ok(Response::Cloud(None))))
    }

    pub fn answer_local(
        &self,
        files: Vec<&str>,
        stamps: Vec<&str>,
        mtimes: Vec<f64>,
    ) -> Option<SyncRequest> {
        let local = (files.into_iter().zip(stamps).zip(mtimes))
            .map(|((file, stamp), mtime)| LocalFile {
                file: file.to_owned(),
                stamp: stamp.to_owned(),
                mtime_ms: mtime as u64,
            })
            .collect();
        self.advance(Some(Ok(Response::Local(local))))
    }

    pub fn answer_names(&self, names: Vec<&str>) -> Option<SyncRequest> {
        self.advance(Some(Ok(Response::Names(crate::owned(names)))))
    }

    pub fn answer_bytes(&self, bytes: Option<&[u8]>) -> Option<SyncRequest> {
        self.advance(Some(Ok(Response::Bytes(bytes.map(<[u8]>::to_vec)))))
    }

    pub fn answer_marks(&self, marker: Option<&str>, stamp: Option<&str>) -> Option<SyncRequest> {
        let marks = Marks {
            marker: marker.map(str::to_owned),
            stamp: stamp.map(str::to_owned),
        };
        self.advance(Some(Ok(Response::Marks(marks))))
    }

    pub fn answer_synced(&self, bytes: Option<&[u8]>, marker: Option<&str>) -> Option<SyncRequest> {
        let synced = bytes.zip(marker).map(|(bytes, marker)| Synced {
            bytes: bytes.to_vec(),
            marker: marker.to_owned(),
        });
        self.advance(Some(Ok(Response::Synced(synced))))
    }

    pub fn answer_happened(&self, happened: bool) -> Option<SyncRequest> {
        self.advance(Some(Ok(Response::Happened(happened))))
    }

    pub fn answer_done(&self) -> Option<SyncRequest> {
        self.advance(Some(Ok(Response::Done)))
    }

    pub fn fail(&self, reason: &str, message: &str) -> Option<SyncRequest> {
        let kind = match reason {
            "accessLost" => io::ErrorKind::PermissionDenied,
            "full" => io::ErrorKind::StorageFull,
            _ => io::ErrorKind::NotConnected,
        };
        self.advance(Some(Err(io::Error::new(kind, message.to_owned()))))
    }

    pub fn take_bytes(&self) -> Vec<u8> {
        std::mem::take(&mut lock(&self.0).payload.bytes)
    }

    pub fn take_expected(&self) -> Option<Vec<u8>> {
        lock(&self.0).payload.expected.take()
    }

    pub fn progress(&self) -> Option<Progress> {
        self.progress_of()
    }

    pub fn changed(&self) -> Vec<String> {
        (lock(&self.0).outcome.as_ref()).map_or_else(Vec::new, |outcome| outcome.changed.clone())
    }
}

/// The steps of all Sync folders together, see `penta_cloud::Round`.
pub struct SyncRound(Mutex<Round>);

impl SyncRound {
    pub fn new() -> Self {
        Self(Mutex::new(Round::default()))
    }

    pub fn progress(&self, run: Arc<SyncRun>) -> Option<Progress> {
        let step = run.progress_of()?;
        Some(lock(&self.0).progress(step))
    }

    pub fn folder_ended(&self, run: Arc<SyncRun>) -> bool {
        lock(&self.0).folder_ended(run.take_outcome())
    }

    pub fn failed(&self, message: &str) {
        lock(&self.0).failed(io::Error::other(message.to_owned()));
    }

    pub fn went_through(&self) -> bool {
        lock(&self.0).went_through()
    }

    pub fn status(&self) -> String {
        status_name(Status::after_all(lock(&self.0).outcomes())).to_owned()
    }
}

/// When Sync steps run, see `interface/cloud.bind`.
pub struct SyncSchedule(Mutex<Schedule>);

impl SyncSchedule {
    pub fn new(now: f64) -> Self {
        Self(Mutex::new(Schedule::new(Timing::default(), ms(now))))
    }

    pub fn came_to_front(&self, now: f64) {
        lock(&self.0).came_to_front(ms(now));
    }

    pub fn went_to_background(&self) {
        lock(&self.0).went_to_background();
    }

    pub fn local_change(&self, now: f64) {
        lock(&self.0).local_change(ms(now));
    }

    pub fn set_online(&self, online: bool, now: f64) {
        lock(&self.0).set_online(online, ms(now));
    }

    pub fn reconnected(&self, now: f64) {
        lock(&self.0).reconnected(ms(now));
    }

    pub fn wait(&self, now: f64) -> Option<f64> {
        lock(&self.0).wait(ms(now)).map(|d| d.as_millis() as f64)
    }

    pub fn take_due(&self, now: f64) -> bool {
        lock(&self.0).take_due(ms(now))
    }

    pub fn round_ended(&self, now: f64, round: Arc<SyncRound>) {
        lock(&self.0).round_ended(ms(now), lock(&round.0).outcomes());
    }
}

fn ms(millis: f64) -> Duration {
    Duration::from_millis(millis.max(0.0) as u64)
}
