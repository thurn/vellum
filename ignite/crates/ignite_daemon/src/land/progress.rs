//! What one landing has reached, kept on the daemon's disk for a run again of the same landing.
//!
//! A landing whose verb process dies (a crash, a kill, a reboot) or whose build is recalled (see
//! `server/outdated.rs`) runs again from its start under the same handle. Its finished checks
//! come from the result cache and usually its stored verdict saves the gate. A verdict cannot
//! serve a ticket that a tip round reverted or that holds switched-off checks or regressions,
//! because it does not say which checks passed, so such a landing, often an urgent repair,
//! planned and ran its whole gate again.
//!
//! So each run notes its handle when it starts, and each gate that passes is saved beside it with
//! everything the rest of the landing takes from a gate. A run again under the same handle uses
//! the saved gate when the commit, its base, the `[gate]` settings and the ticket's held checks
//! are all as they were ([`SavedGate::resume`]). Otherwise it gates as any landing does. The saved
//! gate serves only its own handle, so nothing here changes which landings may share a verdict.
//!
//! The file is `progress/<ticket>.json` beside the landing records, and is deleted once the ticket
//! has landed. Losing it costs only time, so an error is printed and dropped. The rules for its
//! fields are in [`super::records`].

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use ignite_core::ids::{CheckName, Commit, Handle, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{ResultKey, verdict_settings};
use ignite_core::time::Timestamp;

use super::Rebased;
use super::records::Records;
use crate::checks::{CheckRun, Excused, GateRun};
use crate::claim::off_checks::Held;
use crate::server::Context;

/// Files of landings that began longer ago than this are deleted when another landing starts.
const KEEP_SECONDS: f64 = 7.0 * 24.0 * 3600.0;

/// One landing's file.
#[derive(Debug, Serialize, Deserialize)]
struct Progress {
    handle: Handle,
    /// When the landing's first run began.
    began: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    gate: Option<SavedGate>,
}

/// What an earlier run of the same landing left.
pub(super) struct Earlier {
    /// When the landing's first run began.
    pub began: Timestamp,
    pub gate: Option<SavedGate>,
}

/// A gate that passed: what it judged, and what the landing takes from it afterwards.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct SavedGate {
    head: Commit,
    base: Commit,
    /// The `[gate]` section, as [`verdict_settings`] names it.
    settings: String,
    /// The switched-off checks the ticket held, and all its open regressions.
    off: Vec<CheckName>,
    open: BTreeSet<CheckName>,
    /// The checks left out as known to fail, each with its ticket.
    excused: Excused,
    /// The oldest base a family of the gate was judged on, when it is not `base`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    since: Option<Commit>,
    seconds: f64,
    outcomes: Vec<(CheckName, Outcome)>,
    /// The exact passes that switch the ticket's checks on and close its regressions.
    passed_keys: Vec<ResultKey>,
    /// The listings and declared families that confirm a check was deleted.
    listings: BTreeMap<String, BTreeSet<CheckName>>,
    declared: BTreeSet<String>,
    cold_families: Vec<String>,
    scoped: Vec<String>,
    carried: Vec<String>,
    finished: BTreeSet<String>,
    left: usize,
    left_by_family: BTreeMap<String, usize>,
    known_failing: Vec<(CheckName, TicketId)>,
    displaced_catches: Vec<CheckName>,
    deferred_builds: Vec<String>,
    deferred: Vec<String>,
}

/// A saved gate that a run again uses instead of running its own.
pub(super) struct Resumed {
    pub gated: GateRun,
    pub excused: Excused,
    pub since: Option<Commit>,
}

impl SavedGate {
    /// `gated`, a gate that passed for the commit `at` while the ticket held the checks `off`,
    /// leaving out `excused`.
    pub(super) fn new(
        ctx: &Context,
        at: &Rebased,
        off: &Held,
        gated: &GateRun,
        excused: &Excused,
        since: Option<Commit>,
    ) -> SavedGate {
        let gated = gated.clone();
        SavedGate {
            head: at.head.clone(),
            base: at.onto.clone(),
            settings: verdict_settings(&ctx.config),
            off: off.checks_to_restore(),
            open: off.open().clone(),
            excused: excused.clone(),
            since,
            seconds: gated.seconds,
            outcomes: gated.run.outcomes,
            passed_keys: gated.run.passed_keys,
            listings: gated.run.authoritative_listings,
            declared: gated.run.declared_families,
            cold_families: gated.run.cold_families,
            scoped: gated.scoped,
            carried: gated.carried,
            finished: gated.finished,
            left: gated.left,
            left_by_family: gated.left_by_family,
            known_failing: gated.known_failing,
            displaced_catches: gated.displaced_catches,
            deferred_builds: gated.deferred_builds,
            deferred: gated.deferred,
        }
    }

    /// The gate again, when it judged exactly the commit `at` under the settings and held checks
    /// of now. It took this run no time, and its checks count as answered from the cache.
    pub(super) fn resume(self, ctx: &Context, at: &Rebased, off: &Held) -> Option<Resumed> {
        let same = self.head == at.head
            && self.base == at.onto
            && self.settings == verdict_settings(&ctx.config)
            && self.off == off.checks_to_restore()
            && self.open == *off.open();
        if !same {
            return None;
        }
        let run = CheckRun {
            from_cache: u32::try_from(self.outcomes.len()).unwrap_or(u32::MAX),
            outcomes: self.outcomes,
            passed_keys: self.passed_keys,
            authoritative_listings: self.listings,
            declared_families: self.declared,
            cold_families: self.cold_families,
            ..CheckRun::default()
        };
        Some(Resumed {
            gated: GateRun {
                run,
                scoped: self.scoped,
                carried: self.carried,
                finished: self.finished,
                left: self.left,
                left_by_family: self.left_by_family,
                known_failing: self.known_failing,
                displaced_catches: self.displaced_catches,
                deferred_builds: self.deferred_builds,
                deferred: self.deferred,
                ..GateRun::default()
            },
            excused: self.excused,
            since: self.since,
        })
    }
}

impl Records {
    fn progress_path(&self, ticket: &TicketId) -> PathBuf {
        self.progress_dir().join(format!("{ticket}.json"))
    }

    /// Notes that a run of the landing `handle` of `ticket` starts at `now`, and returns what an
    /// earlier run under the same handle left; `None` for the landing's first run.
    pub(super) fn begin_run(
        &self,
        ticket: &TicketId,
        handle: &Handle,
        now: Timestamp,
    ) -> Option<Earlier> {
        let path = self.progress_path(ticket);
        if let Some(earlier) = read(&path).filter(|progress| progress.handle == *handle) {
            return Some(Earlier {
                began: earlier.began,
                gate: earlier.gate,
            });
        }
        for entry in fs::read_dir(self.progress_dir())
            .into_iter()
            .flatten()
            .flatten()
        {
            let stale =
                read(&entry.path()).is_none_or(|old| now.seconds_since(old.began) > KEEP_SECONDS);
            if stale {
                let _ = fs::remove_file(entry.path());
            }
        }
        self.write_progress(
            ticket,
            &Progress {
                handle: handle.clone(),
                began: now,
                gate: None,
            },
        );
        None
    }

    /// Saves `gate`, which passed, for a run again of the landing running now. A landing with no
    /// handle is never run again, so it saves nothing.
    pub(super) fn save_gate(&self, ticket: &TicketId, gate: SavedGate) {
        let handle = crate::steps::current().and_then(|activity| activity.handle());
        let Some(mut progress) =
            read(&self.progress_path(ticket)).filter(|p| Some(&p.handle) == handle.as_ref())
        else {
            return;
        };
        progress.gate = Some(gate);
        self.write_progress(ticket, &progress);
    }

    /// Forgets what the landings of `ticket` had reached, once it has landed.
    pub(super) fn forget_progress(&self, ticket: &TicketId) {
        let _ = fs::remove_file(self.progress_path(ticket));
    }

    /// Writes through a temporary file renamed over the old one, so that a process that dies
    /// here leaves the old file or the new one.
    fn write_progress(&self, ticket: &TicketId, progress: &Progress) {
        let path = self.progress_path(ticket);
        let temporary = path.with_extension("json.tmp");
        let written = fs::create_dir_all(self.progress_dir()).and_then(|()| {
            let text = serde_json::to_vec(progress).map_err(std::io::Error::other)?;
            fs::write(&temporary, text)?;
            fs::rename(&temporary, &path)
        });
        if let Err(error) = written {
            eprintln!("ignite: the progress of {ticket}'s landing was not saved: {error}");
        }
    }
}

fn read(path: &std::path::Path) -> Option<Progress> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}
