//! Landing records: what a landing pushed, kept on the daemon's disk until the hub knows.
//!
//! A landing writes its record before it pushes, in the state `pushing`. A push the remote
//! accepts moves it to `pushed`; a push the remote refuses deletes it. A push that fails with no
//! answer leaves it `pushing`, because the remote may have taken the commit before the failure;
//! the daemon's sender settles such a record once it is old enough (see `resolve`).
//! A `pushed` record is sent to the hub (`POST /landed`, which closes the ticket). It stays
//! on disk until the hub confirms the landing and has no successor reservation left. That
//! lets the daemon's sender recover a reply lost after the hub closed the ticket, and retry
//! the hand-off while the landing worker is still finishing its turn.
//!
//! A landing finishes under the build that started it, so its records are read and written by
//! landings and daemons of several builds at once, older and newer. The same holds for the files
//! in the folders beside them (`verdicts`, `progress`) and for the rows of the local database (see
//! `ignite_store::local`). So a change to any of them follows the rule of the host protocol
//! (`ignite_core::protocol::host`): it adds an optional field with a default, and never renames,
//! retypes or removes one, adds a variant to a stored enum, or gives a field a new meaning. An
//! older build ignores a field it does not know and drops it when it writes the file again, so a
//! reader takes a missing field to mean that nothing is known, never that there is nothing.

use std::collections::HashSet;
use std::fs;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

mod refusal;
mod retry;
pub(crate) use retry::RetryGap;

use serde::{Deserialize, Serialize};

use ignite_core::dispatch_pressure::DispatchPressure;
use ignite_core::ids::{CheckName, Commit, TicketId, TreeId};
use ignite_core::protocol::hub::{Landed, Reservation};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Error, Hub, Result};

use crate::server::Context;

/// Where a landing's push stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordState {
    /// Written before the push. Found after a restart, it means the daemon stopped mid-push.
    Pushing,
    /// The remote accepted the push; the hub has not been told yet.
    Pushed,
}

/// One landing, as written to disk.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LandingRecord {
    pub landed: Landed,
    /// The commit pushed to the integration branch.
    pub commit: Commit,
    pub state: RecordState,
    /// When the landing wrote the record in the state `pushing`. A record from before this
    /// field existed has none and counts as old.
    #[serde(default)]
    pub written_at: Option<Timestamp>,
    /// The ticket tree the landing came from, so that whoever settles a `pushing` record can
    /// release it. A record from before this field existed has none.
    #[serde(default)]
    pub tree: Option<TreeId>,
}

impl LandingRecord {
    /// The work token expires when the ticket closes. Save the gate with the push so the
    /// first delivery and any recovery send the same measurements before that happens.
    pub(super) fn begin_push(&mut self, staging: &str) -> bool {
        let Some(activity) = crate::steps::current() else {
            return true;
        };
        let reason = format!("its push to {staging} has begun");
        let reply = activity.refuse_with_sample(&reason);
        self.landed.cloud_gate = reply.cloud_gate.filter(|sample| sample.is_valid());
        reply.refused
    }

    pub(super) fn pushed(&mut self, at: Timestamp) {
        self.state = RecordState::Pushed;
        if let Some(sample) = &mut self.landed.cloud_gate {
            sample.at = at.max(sample.at);
        }
    }
}

/// The records of one daemon, one JSON file per ticket in one directory.
#[derive(Clone)]
pub struct Records {
    dir: PathBuf,
    retry: Option<retry::RetryRecords>,
    /// The `staging` failures that the landing command running in each tree has compared.
    compared: Arc<Mutex<HashSet<Compared>>>,
}

/// The landing's tree, a check, and the `staging` commit where it was seen failing.
type Compared = (Option<TreeId>, CheckName, Commit);

impl Records {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            retry: None,
            compared: Arc::default(),
        }
    }

    /// Starts a landing command: a new attempt compares again what an earlier one compared.
    pub(super) fn forget_compared(&self, tree: Option<&TreeId>) {
        if let Ok(mut compared) = self.compared.lock() {
            compared.retain(|(of, _, _)| of.as_ref() != tree);
        }
    }

    pub(super) fn note_compared(&self, ctx: &Context, check: &CheckName, at: &Commit) {
        if let Ok(mut compared) = self.compared.lock() {
            compared.insert((ctx.tree.clone(), check.clone(), at.clone()));
        }
    }

    pub(super) fn compared_here(&self, ctx: &Context, check: &CheckName, at: &Commit) -> bool {
        let key = (ctx.tree.clone(), check.clone(), at.clone());
        self.compared.lock().is_ok_and(|c| c.contains(&key))
    }

    /// The folder, beside the records, where each ticket's last stored verdict is noted (see
    /// `by_verdict::rebased`). `all` reads only the records' own files, so it never sees it.
    pub(super) fn verdicts_dir(&self) -> PathBuf {
        self.dir.join("verdicts")
    }

    /// The folder where landings keep completed baseline comparisons for retries.
    pub(super) fn comparisons_dir(&self) -> PathBuf {
        self.dir.join("comparisons")
    }

    /// The folder, beside the records, where each running landing keeps what it has reached (see
    /// [`super::progress`]).
    pub(super) fn progress_dir(&self) -> PathBuf {
        self.dir.join("progress")
    }

    fn path(&self, ticket: &TicketId) -> PathBuf {
        self.dir.join(format!("{ticket}.json"))
    }

    /// The ticket's record, if one is on disk.
    pub fn get(&self, ticket: &TicketId) -> Result<Option<LandingRecord>> {
        match fs::read_to_string(self.path(ticket)) {
            Ok(text) => serde_json::from_str(&text)
                .map(Some)
                .map_err(|e| Error::Invalid(format!("landing record of {ticket}: {e}"))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            // A file that is not UTF-8 is as bad as one that is not JSON.
            Err(error) if error.kind() == std::io::ErrorKind::InvalidData => Err(Error::Invalid(
                format!("landing record of {ticket}: {error}"),
            )),
            Err(error) => Err(error.into()),
        }
    }

    /// Writes the record and flushes it to the disk before returning, through a temporary file
    /// renamed over the old one, so a crash leaves either the old record or the new one.
    pub fn write(&self, record: &LandingRecord) -> Result<()> {
        fs::create_dir_all(&self.dir)?;
        let path = self.path(&record.landed.ticket);
        let temporary = path.with_extension("json.tmp");
        let text = serde_json::to_vec_pretty(record).map_err(|e| Error::Invalid(e.to_string()))?;
        let mut file = fs::File::create(&temporary)?;
        file.write_all(&text)?;
        file.sync_all()?;
        fs::rename(&temporary, &path)?;
        Ok(())
    }

    /// Deletes the ticket's record; a missing one is not an error.
    pub fn remove(&self, ticket: &TicketId) -> Result<()> {
        match fs::remove_file(self.path(ticket)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        }
    }

    /// Deletes the ticket's record only if it is for `commit`. A landing that is refused removes
    /// the record it wrote, never one that another landing of the same ticket wrote since.
    pub fn remove_if(&self, ticket: &TicketId, commit: &Commit) -> Result<()> {
        match self.get(ticket) {
            Ok(Some(record)) if record.commit == *commit => self.remove(ticket),
            // A record that cannot be read is not this landing's; `all` sets it aside.
            Ok(_) | Err(Error::Invalid(_)) => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// Every readable record on disk, in the order of their file names. A file that is not a
    /// valid record is moved aside to `<name>.json.bad` and reported on standard error, so one
    /// bad file cannot stop the delivery of the others.
    pub fn all(&self) -> Result<Vec<LandingRecord>> {
        let entries = match fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error.into()),
        };
        let mut names: Vec<String> = entries
            .filter_map(std::result::Result::ok)
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter_map(|name| name.strip_suffix(".json").map(str::to_owned))
            .collect();
        names.sort();
        let mut records = Vec::new();
        for name in names {
            let parsed = TicketId::new(name.clone())
                .map_err(|e| Error::Invalid(e.to_string()))
                .and_then(|ticket| self.get(&ticket));
            match parsed {
                Ok(record) => records.extend(record),
                Err(Error::Io(error)) => return Err(Error::Io(error)),
                Err(error) => self.set_aside(&name, &error),
            }
        }
        Ok(records)
    }

    /// Renames `<name>.json` to `<name>.json.bad` so it is read no more but stays for a person
    /// to look at.
    fn set_aside(&self, name: &str, error: &Error) {
        let from = self.dir.join(format!("{name}.json"));
        let to = self.dir.join(format!("{name}.json.bad"));
        match fs::rename(&from, &to) {
            Ok(()) => eprintln!(
                "ignite: landing record {name}.json is unreadable ({error}); moved to {}",
                to.display()
            ),
            Err(rename) => eprintln!(
                "ignite: landing record {name}.json is unreadable ({error}) and could not be \
                 moved aside: {rename}"
            ),
        }
    }

    /// Records one pushed landing at the hub and returns any successor still reserved for it.
    pub fn deliver(
        &self,
        hub: &dyn Hub,
        record: &LandingRecord,
        pressure: Result<Option<DispatchPressure>>,
    ) -> Result<Option<Reservation>> {
        let mut landed = record.landed.clone();
        match pressure {
            Ok(pressure) => landed.pressure = pressure,
            Err(_) => landed.defer_successor = true,
        }
        let reply = hub.landed(&landed)?;
        if reply.next.is_none() {
            self.remove_if(&record.landed.ticket, &record.commit)?;
        }
        Ok(reply.next)
    }

    /// Sends the pushed records and offers each still-reserved successor to the caller.
    /// It stops at the first sign that the hub cannot be reached.
    pub fn deliver_all(
        &self,
        hub: &dyn Hub,
        mut handoff: impl FnMut(&Landed, &Reservation),
        mut pressure: impl FnMut() -> Result<Option<DispatchPressure>>,
    ) -> Result<Vec<TicketId>> {
        let mut closed = Vec::new();
        for record in self.all()? {
            if record.state != RecordState::Pushed {
                continue;
            }
            match self.deliver(hub, &record, pressure()) {
                Ok(next) => {
                    if let Some(next) = next {
                        handoff(&record.landed, &next);
                    }
                    closed.push(record.landed.ticket);
                }
                Err(error @ Error::Unreachable(_)) => return Err(error),
                Err(error) if is_permanent_conflict(&error) => {
                    if let Err(remove_error) = self.remove_if(&record.landed.ticket, &record.commit)
                    {
                        eprintln!(
                            "ignite: landing of {} was rejected ({error}) and its record could \
                             not be removed: {remove_error}",
                            record.landed.ticket
                        );
                    } else {
                        eprintln!(
                            "ignite: dropped landing record for {} ({error})",
                            record.landed.ticket
                        );
                    }
                }
                Err(error) => eprintln!(
                    "ignite: the landing of {} was not recorded: {error}",
                    record.landed.ticket
                ),
            }
        }
        Ok(closed)
    }
}

/// Whether `error` is a permanent rejection from `/landed` because the ticket is already closed
/// or is held by another session. Retrying such a record cannot succeed.
fn is_permanent_conflict(error: &Error) -> bool {
    matches!(
        error,
        Error::Conflict(message)
            if message.contains("is not held by")
                || message.contains("another session holds the ticket")
    )
}

impl super::Landing {
    /// A gate may have found failures that also exist on the unmodified
    /// branch. Exclude those before crediting a later change with the repair.
    pub(super) fn observe_gate(
        &self,
        options: &crate::checks::RunOptions,
        gated: &crate::checks::GateRun,
        excused: &crate::checks::Excused,
    ) {
        let failed: Vec<_> = gated
            .run
            .outcomes
            .iter()
            .filter(|(_, outcome)| *outcome == ignite_core::protocol::Outcome::Fail)
            .map(|(name, _)| name.clone())
            .collect();
        let baseline: Vec<_> = excused
            .keys()
            .chain(gated.unfiled_regressions.keys())
            .chain(gated.known_failing.iter().map(|(check, _)| check))
            .cloned()
            .collect();
        self.gate.gate_history(options, &failed, &baseline);
    }
}
