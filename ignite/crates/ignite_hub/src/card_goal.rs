//! How many cards there are to implement, which a command of the repository counts
//! (`[cards.goal]`).
//!
//! The command may ask a service on the internet, so no page waits for it: a thread runs it when
//! the hub starts and then on its schedule, and the page shows what it last printed. When a run
//! fails, the earlier numbers stay beside the error.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use serde::Deserialize;

use ignite_core::cards::Goal;
use ignite_core::time::Timestamp;
use ignite_core::traits::{Clock, Result};

use crate::card_counts::run;

/// How often the thread looks whether a run is due.
const LOOK: Duration = Duration::from_secs(60);
/// The longest wait before a failed run is tried again, in seconds.
const RETRY_S: f64 = 3600.0;

/// What the command prints.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct Counted {
    /// The cards in the goal.
    pub count: i64,
    /// The implemented cards that the goal leaves out.
    #[serde(default)]
    pub outside: i64,
}

/// What is known of the goal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Known {
    /// The last numbers printed, and when.
    pub counted: Option<(Timestamp, Counted)>,
    /// Why the last run failed, if it did.
    pub error: Option<String>,
    tried: Option<Timestamp>,
}

/// The goal of one checkout.
#[derive(Debug)]
pub struct CardGoal {
    repo: PathBuf,
    remote: String,
    staging: String,
    goal: Goal,
    known: Mutex<Known>,
}

impl CardGoal {
    pub(crate) fn new(repo: PathBuf, remote: String, staging: String, goal: Goal) -> Self {
        Self {
            repo,
            remote,
            staging,
            goal,
            known: Mutex::default(),
        }
    }

    /// The sentence that says which cards the goal counts.
    pub fn note(&self) -> &str {
        &self.goal.note
    }

    pub fn known(&self) -> Known {
        self.known
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Runs the command if it is due at `now`.
    pub fn refresh(&self, now: Timestamp) {
        let known = self.known();
        let every = f64::from(self.goal.every_hours) * 3600.0;
        let wait = if known.error.is_some() {
            every.min(RETRY_S)
        } else {
            every
        };
        // A run from the future, as after the clock went back, does not count.
        if known
            .tried
            .is_some_and(|tried| (0.0..wait).contains(&now.seconds_since(tried)))
        {
            return;
        }
        let counted = self.count();
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        known.tried = Some(now);
        match counted {
            Ok(counted) => {
                known.counted = Some((now, counted));
                known.error = None;
            }
            Err(error) => known.error = Some(error.to_string()),
        }
    }

    fn count(&self) -> Result<Counted> {
        let tip = ignite_git::refs::cached_tip(&self.repo, &self.remote, &self.staging)?;
        run(&self.repo, "cards.goal", &self.goal.command, &tip)
    }

    /// Keeps the goal current on a thread of its own, which ends once the goal is dropped.
    pub(crate) fn keep_current(goal: &Arc<Self>, clock: impl Clock + Send + 'static) {
        let goal = Arc::downgrade(goal);
        thread::spawn(move || {
            while let Some(goal) = goal.upgrade() {
                goal.refresh(clock.now());
                drop(goal);
                thread::sleep(LOOK);
            }
        });
    }
}
