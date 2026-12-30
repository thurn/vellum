//! How many cards were implemented at each moment, rebuilt from `staging`'s history.
//!
//! Most implemented cards have one file each, so git already holds their record: the number now
//! is the number of matching files at the tip, and the number at an earlier moment is that minus
//! what later commits added. The rest have no file, and a command of the repository says how
//! many there were at each moment (`[cards.fileless]`). Nothing is stored in the hub's database,
//! so the page has its full history from the first time it is served.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};

use serde::Deserialize;
use serde::de::DeserializeOwned;

use ignite_core::cards::{Cards, Sets};
use ignite_core::ids::Commit;
use ignite_core::time::Timestamp;
use ignite_core::traits::{Error, Result};
use ignite_git::file_counts::{self, Change};

use crate::card_goal::CardGoal;

/// How far back a history reaches, in days: the longest range the Cards page offers.
pub const DAYS: f64 = 30.0;

/// From `at` until the next entry, `count` implemented cards had no file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct Entry {
    pub at: Timestamp,
    pub count: i64,
}

/// The number of implemented cards at `staging`'s tip and how it changed in the last [`DAYS`]
/// days.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct History {
    /// The card files at the tip.
    files: i64,
    /// The changes to the number of card files, newest first.
    changes: Vec<Change>,
    /// The cards without a file, oldest first.
    fileless: Vec<Entry>,
    /// Why the cards without a file could not be counted, when they could not.
    pub missing: Option<String>,
}

impl History {
    /// How many cards are implemented at the tip.
    pub fn total(&self) -> i64 {
        self.files + self.fileless.last().map_or(0, |entry| entry.count)
    }

    /// How many cards were implemented at `moment`.
    pub fn at(&self, moment: Timestamp) -> i64 {
        let later = self.changes.iter().filter(|change| change.at > moment);
        let fileless = self
            .fileless
            .iter()
            .rfind(|entry| entry.at <= moment)
            .or(self.fileless.first());
        self.files - later.map(|change| change.net).sum::<i64>()
            + fileless.map_or(0, |entry| entry.count)
    }
}

/// The cards of one checkout, with the history last read from it.
#[derive(Debug)]
pub struct CardFiles {
    repo: PathBuf,
    remote: String,
    staging: String,
    cards: Cards,
    goal: Option<Arc<CardGoal>>,
    kept: Mutex<Kept>,
}

/// What was last read, each with the tip it was read at.
#[derive(Debug, Default)]
struct Kept {
    /// It stays right as time passes, because it only ever reaches further back than a later
    /// reader needs.
    history: Option<(Commit, Arc<History>)>,
    fileless: Option<(Commit, Vec<Entry>)>,
}

impl CardFiles {
    pub fn new(repo: PathBuf, remote: String, staging: String, cards: Cards) -> Self {
        let goal = cards.goal.clone().map(|goal| {
            Arc::new(CardGoal::new(
                repo.clone(),
                remote.clone(),
                staging.clone(),
                goal,
            ))
        });
        Self {
            repo,
            remote,
            staging,
            cards,
            goal,
            kept: Mutex::default(),
        }
    }

    /// What the count covers, as `ignite.toml` says it.
    pub fn note(&self) -> &str {
        &self.cards.note
    }

    /// How to find the complete sets, if `ignite.toml` says.
    pub fn sets(&self) -> Option<&Sets> {
        self.cards.sets.as_ref()
    }

    /// How many cards there are to implement, if `ignite.toml` says how to count them.
    pub fn goal(&self) -> Option<&Arc<CardGoal>> {
        self.goal.as_ref()
    }

    /// The history as of the last fetch of `staging`, read from git again only when the tip has
    /// moved.
    pub fn history(&self, now: Timestamp) -> Result<Arc<History>> {
        let tip = ignite_git::refs::cached_tip(&self.repo, &self.remote, &self.staging)?;
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, history)) = &kept.history
            && *at == tip
        {
            return Ok(Arc::clone(history));
        }
        let since = now.plus_seconds(-DAYS * 86_400.0);
        let files = file_counts::at(&self.repo, &tip, &self.cards.files)?;
        let changes = file_counts::changes(&self.repo, &tip, since, &self.cards.files)?;
        let (fileless, missing) = match self.fileless(&mut kept, &tip) {
            Ok(entries) => (entries, None),
            Err(error) => (Vec::new(), Some(error.to_string())),
        };
        let history = Arc::new(History {
            files: i64::try_from(files).unwrap_or(i64::MAX),
            changes,
            fileless,
            missing,
        });
        kept.history = Some((tip, Arc::clone(&history)));
        Ok(history)
    }

    /// The cards without a file as of `tip`: what the command last printed, unless a file it
    /// depends on has changed since.
    fn fileless(&self, kept: &mut Kept, tip: &Commit) -> Result<Vec<Entry>> {
        let Some(fileless) = &self.cards.fileless else {
            return Ok(Vec::new());
        };
        if let Some((at, entries)) = &kept.fileless
            && !file_counts::differ(&self.repo, at, tip, &fileless.inputs)?
        {
            return Ok(entries.clone());
        }
        let entries = run::<Vec<Entry>>(&self.repo, "cards.fileless", &fileless.command, tip)?;
        kept.fileless = Some((tip.clone(), entries.clone()));
        Ok(entries)
    }
}

/// Runs `command`, which the table `table` of `ignite.toml` names, for `tip` in `repo` and reads
/// the JSON it prints.
pub(crate) fn run<T: DeserializeOwned>(
    repo: &Path,
    table: &str,
    command: &[String],
    tip: &Commit,
) -> Result<T> {
    let args: Vec<String> = command
        .iter()
        .map(|arg| arg.replace("{tip}", tip.as_str()))
        .collect();
    let name = args.join(" ");
    let (program, rest) = args
        .split_first()
        .ok_or_else(|| Error::Invalid(format!("the `{table}` command is empty")))?;
    let out = Command::new(program)
        .args(rest)
        .current_dir(repo)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| Error::Io(format!("cannot run `{name}`: {error}")))?;
    if !out.status.success() {
        let printed = String::from_utf8_lossy(&out.stderr);
        let reason = printed.trim().lines().last().unwrap_or_default();
        return Err(Error::Io(format!("`{name}` failed: {reason}")));
    }
    serde_json::from_slice(&out.stdout)
        .map_err(|error| Error::Invalid(format!("`{name}` printed no counts: {error}")))
}
