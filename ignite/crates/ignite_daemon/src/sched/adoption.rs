//! Taking over the grants of commands that a previous daemon started and that still run.

use std::path::PathBuf;

use ignite_core::ids::TicketId;
use ignite_core::protocol::Class;
use ignite_core::traits::Reserve;

use super::{Grant, RunGrant, Scheduler, Urgency};

/// How an adopted grant keeps following its command after a daemon restart: the cores file its
/// jobserver reads, the cores it asked for, and whether it gives cores back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Follow {
    pub cores_file: PathBuf,
    pub asked: u32,
    pub shrinks: bool,
}

/// A grant a previous daemon made, as [`Scheduler::adopt_all`] records it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adoption {
    pub class: Class,
    /// The grant's size: its cores file's number, or its first size without one.
    pub cores: u32,
    pub resources: Vec<String>,
    pub memory_mb: Option<u64>,
    pub follow: Option<Follow>,
    /// The reserve the grant was made from, if any. An adopted grant on the tip reserve holds
    /// its cores again until it is released.
    pub reserve: Option<Reserve>,
    /// The ticket whose agent priority the original grant used.
    pub priority_ticket: Option<TicketId>,
    /// The urgency the original grant was made with.
    pub urgency: Option<Urgency>,
    /// For an `ignite run` or a justiciar's test, what it was granted at the start.
    pub run: Option<RunGrant>,
}

impl Scheduler {
    /// Records a grant a previous daemon made to a command that still runs (see
    /// [`Ledger::adopt`]). Release it with [`Self::release`] when the command ends.
    pub fn adopt(
        &self,
        class: Class,
        cores: u32,
        resources: Vec<String>,
        memory_mb: Option<u64>,
        follow: Option<Follow>,
    ) -> Grant {
        let mut grants = self.adopt_all(vec![Adoption {
            class,
            cores,
            resources,
            memory_mb,
            follow,
            reserve: None,
            priority_ticket: None,
            urgency: None,
            run: None,
        }]);
        grants.pop().expect("one grant for one adoption")
    }

    /// Records every grant a previous daemon made to a command that still runs, in one step,
    /// and returns them in the same order.
    ///
    /// Adopting them one at a time, with a scheduling step after each, granted more cores than
    /// the machine has: the step after the first adoptions grew those grants into cores that
    /// looked free but that commands not yet adopted held, and adopting those commands then
    /// pushed the total past the cores (20 of 18 after a restart on 2026-11-18, with an agent
    /// grant adopted at one core grown to nine before a ten-core one was adopted).
    pub fn adopt_all(&self, adoptions: Vec<Adoption>) -> Vec<Grant> {
        let mut state = self.lock();
        let max = state.ledger.limits().max_per_command();
        let mut grants = Vec::with_capacity(adoptions.len());
        for adoption in adoptions {
            let max = adoption.run.map_or(max, |run| max.min(run.limit)).max(1);
            let grows_to = adoption.follow.as_ref().map(|f| f.asked.clamp(1, max));
            let shrinks = adoption.follow.as_ref().is_some_and(|f| f.shrinks);
            let id = state.ledger.adopt(
                adoption.class,
                adoption.cores,
                adoption.resources.clone(),
                adoption.memory_mb,
                grows_to,
                shrinks,
            );
            if let Some(follow) = &adoption.follow
                && (follow.shrinks || adoption.cores > max)
            {
                state.ledger.adopt_alone(id, follow.asked);
            }
            if let Some(reserve) = adoption.reserve {
                state.ledger.adopt_reserved(id, reserve);
            }
            state
                .ledger
                .record_priority(id, adoption.priority_ticket.clone(), adoption.urgency);
            if let Some(run) = adoption.run {
                state.ledger.adopt_run(id, run);
            }
            let cores_file = adoption.follow.map(|f| f.cores_file);
            if let Some(file) = &cores_file {
                state.files.insert(id, file.clone());
            }
            grants.push(Grant {
                id,
                cores: adoption.cores.max(1),
                resources: adoption.resources,
                queued_s: 0,
                cores_file,
                priority_ticket: adoption.priority_ticket,
                urgency: adoption.urgency,
            });
        }
        self.advance(&mut state);
        grants
    }
}
