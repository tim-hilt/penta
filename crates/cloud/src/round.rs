//! One round of Sync: a step for each Sync folder, one after the other
//! (`folders::FOLDERS`). Adds up what the steps do, so that the user sees one
//! Cloud Backing. No I/O (ADR-0016): the native runner and the web app both
//! drive it.

use std::io;

use crate::step::{Progress, StepOutcome};

/// What the steps of a round did so far.
#[derive(Debug, Default)]
pub struct Round {
    outcomes: Vec<StepOutcome>,
    /// The transfers of the folders that ended.
    ended: (u32, u32),
    /// Those of the folder under way, once their number is known.
    current: Option<Progress>,
}

impl Round {
    /// The step under way is at `progress`; gives how far all folders are
    /// together. Each folder adds its transfers once it knows them, so the
    /// total grows as the folders come up.
    pub fn progress(&mut self, progress: Progress) -> Progress {
        self.current = Some(progress);
        Progress {
            done: self.ended.0 + progress.done,
            total: self.ended.1 + progress.total,
        }
    }

    /// The step under way ended. Whether the next folder is to be Synced: not
    /// once access is lost, as every further call would be rejected too.
    #[must_use]
    pub fn folder_ended(&mut self, outcome: StepOutcome) -> bool {
        if let Some(current) = self.current.take() {
            self.ended.0 += current.done;
            self.ended.1 += current.total;
        }
        let goes_on = !outcome.access_lost;
        self.outcomes.push(outcome);
        goes_on
    }

    /// The round could not go on, for a reason outside its steps.
    pub fn failed(&mut self, error: io::Error) {
        self.outcomes.push(StepOutcome {
            error: Some(error),
            ..StepOutcome::default()
        });
    }

    /// Whether no step met an error: a Context may then settle what arrived
    /// (`Merge::settle`).
    pub fn went_through(&self) -> bool {
        (self.outcomes.iter()).all(|o| o.error.is_none() && !o.access_lost)
    }

    /// The outcome of each folder that ran, in order.
    pub fn outcomes(&self) -> &[StepOutcome] {
        &self.outcomes
    }

    pub fn into_outcomes(self) -> Vec<StepOutcome> {
        self.outcomes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(done: u32, total: u32) -> Progress {
        Progress { done, total }
    }

    #[test]
    fn progress_counts_the_transfers_of_all_folders_together() {
        let mut round = Round::default();
        assert_eq!(round.progress(at(0, 2)), at(0, 2));
        assert_eq!(round.progress(at(2, 2)), at(2, 2));
        assert!(round.folder_ended(StepOutcome::default()));
        // One without transfers adds nothing.
        assert!(round.folder_ended(StepOutcome::default()));
        assert_eq!(round.progress(at(1, 3)), at(3, 5));
    }

    #[test]
    fn an_error_lets_the_other_folders_sync_and_lost_access_does_not() {
        let mut round = Round::default();
        assert!(round.went_through());
        assert!(round.folder_ended(StepOutcome {
            error: Some(io::ErrorKind::NotConnected.into()),
            ..StepOutcome::default()
        }));
        assert!(!round.went_through());

        let mut round = Round::default();
        assert!(!round.folder_ended(StepOutcome {
            access_lost: true,
            ..StepOutcome::default()
        }));
        assert!(!round.went_through());
    }
}
