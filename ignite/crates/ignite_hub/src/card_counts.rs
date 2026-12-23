//! How many cards were implemented at each moment, rebuilt from `staging`'s history.
//!
//! Each implemented card has one file, so git already holds the whole record: the number now is
//! the number of matching files at the tip, and the number at an earlier moment is that minus
//! what later commits added. Nothing is stored in the hub's database, so the page has its full
//! history from the first time it is served.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use ignite_core::cards::Cards;
use ignite_core::ids::Commit;
use ignite_core::time::Timestamp;
use ignite_core::traits::Result;
use ignite_git::file_counts::{self, Change};

/// How far back a history reaches, in days: the longest range the Cards page offers.
pub const DAYS: f64 = 30.0;

/// The number of implemented cards at `staging`'s tip and every change to it in the last
/// [`DAYS`] days.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct History {
    pub total: i64,
    /// Newest first.
    pub changes: Vec<Change>,
}

impl History {
    /// How many cards were implemented at `moment`.
    pub fn at(&self, moment: Timestamp) -> i64 {
        let later = self.changes.iter().filter(|change| change.at > moment);
        self.total - later.map(|change| change.net).sum::<i64>()
    }
}

/// The card files of one checkout, with the history last read from it.
#[derive(Debug)]
pub struct CardFiles {
    repo: PathBuf,
    remote: String,
    staging: String,
    cards: Cards,
    /// The history as of a tip. It stays right as time passes, because it only ever reaches
    /// further back than a later reader needs.
    kept: Mutex<Option<(Commit, Arc<History>)>>,
}

impl CardFiles {
    pub fn new(repo: PathBuf, remote: String, staging: String, cards: Cards) -> Self {
        Self {
            repo,
            remote,
            staging,
            cards,
            kept: Mutex::new(None),
        }
    }

    /// What the count leaves out, as `ignite.toml` says it.
    pub fn note(&self) -> &str {
        &self.cards.note
    }

    /// The history as of the last fetch of `staging`, read from git again only when the tip has
    /// moved.
    pub fn history(&self, now: Timestamp) -> Result<Arc<History>> {
        let tip = ignite_git::refs::cached_tip(&self.repo, &self.remote, &self.staging)?;
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, history)) = kept.as_ref()
            && *at == tip
        {
            return Ok(Arc::clone(history));
        }
        let since = now.plus_seconds(-DAYS * 86_400.0);
        let total = file_counts::at(&self.repo, &tip, &self.cards.files)?;
        let history = Arc::new(History {
            total: i64::try_from(total).unwrap_or(i64::MAX),
            changes: file_counts::changes(&self.repo, &tip, since, &self.cards.files)?,
        });
        *kept = Some((tip, Arc::clone(&history)));
        Ok(history)
    }
}
