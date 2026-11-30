use super::*;
use std::sync::Condvar;

/// The Gallery's by-date order, for saves that don't care what the Gallery
/// shows.
pub(crate) fn by_date() -> Sort {
    Sort {
        key: SortKey::DateImported,
        reversed: false,
    }
}

/// Counts what a background thread does, and wakes tests waiting on it, so
/// they wait on the event, not on a timer (CODING_STANDARDS.md).
#[derive(Clone, Default)]
pub(crate) struct Signal(Arc<(Mutex<usize>, Condvar)>);

impl Signal {
    /// Counts one event, and wakes the waiting tests.
    fn raise(&self) -> usize {
        let (count, raised) = &*self.0;
        let mut count = count.lock().unwrap();
        *count += 1;
        raised.notify_all();
        *count
    }

    /// How many events there were.
    pub(crate) fn count(&self) -> usize {
        *self.0.0.lock().unwrap()
    }

    /// Returns once `condition` holds, checking it again after each event;
    /// fails if it doesn't within 5 s.
    pub(crate) fn wait_until(&self, condition: impl Fn() -> bool) {
        let (count, raised) = &*self.0;
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            // Read before `condition`, so an event while it runs isn't missed.
            let seen = *count.lock().unwrap();
            if condition() {
                return;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "condition never became true");
            let _ = raised
                .wait_timeout_while(count.lock().unwrap(), left, |count| *count == seen)
                .unwrap();
        }
    }
}

/// Counts the calls to `gallery_changed`.
#[derive(Clone, Default)]
pub(crate) struct Gallery(pub(crate) Signal);

impl GalleryObserver for Gallery {
    fn gallery_changed(&self) {
        self.0.raise();
    }
}

/// A reader that refuses the first read and then reads every PDF as
/// `details`, the way a pass finds a locked PDF that a later one opens.
/// Its `Signal` counts the reads.
#[derive(Clone)]
pub(crate) struct RefusesOnce(pub(crate) Signal, Details);

impl RefusesOnce {
    pub(crate) fn new(details: Details) -> Self {
        Self(Signal::default(), details)
    }
}

impl PdfReader for RefusesOnce {
    fn read(&self, _: &Path) -> Result<Details, PdfProblem> {
        if self.0.raise() == 1 {
            return Err(PdfProblem::Locked);
        }
        Ok(self.1.clone())
    }
}

/// A reader that reads every PDF as one page without a title. Its `Signal`
/// counts the reads.
#[derive(Clone, Default)]
pub(crate) struct Reads(pub(crate) Signal);

impl PdfReader for Reads {
    fn read(&self, path: &Path) -> Result<Details, PdfProblem> {
        self.0.raise();
        one_page(path)
    }
}

/// Reads every PDF as one page, with neither title nor author.
pub(crate) fn one_page(_: &Path) -> Result<Details, PdfProblem> {
    Ok(Details {
        title: None,
        author: None,
        size: Size::Pages(1),
    })
}

/// A closure is a reader: it reads each PDF as the closure says.
impl<F: Fn(&Path) -> Result<Details, PdfProblem> + Send + Sync> PdfReader for F {
    fn read(&self, path: &Path) -> Result<Details, PdfProblem> {
        self(path)
    }
}
