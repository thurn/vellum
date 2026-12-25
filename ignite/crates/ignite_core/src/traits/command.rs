//! A supervised command and the CPU reserve it may draw on.
use crate::ids::{SessionId, TicketId, TreeId};
use crate::protocol::Class;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// One command for a supervisor to run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandSpec {
    /// The program and its arguments.
    pub args: Vec<String>,
    pub cwd: PathBuf,
    /// Variables added to the daemon's environment.
    pub env: Vec<(String, String)>,
    pub class: Class,
    /// Cores wanted; the grant may be smaller.
    pub cores: u32,
    /// Shared resources held while it runs.
    pub resources: Vec<String>,
    /// The command rereads the file `IGNITE_CORES_FILE` names while it runs and starts more
    /// threads as its grant grows (`grows` on a family or product).
    pub grows: bool,
    pub tree: Option<TreeId>,
    pub ticket: Option<TicketId>,
    /// Seconds the command may run before its supervisor ends it with everything it started.
    /// Time spent waiting for cores does not count. `None` lets it run until it exits.
    pub hang_limit_s: Option<u64>,
    /// Cores set aside for this kind of command, outside the cores the scheduler shares among
    /// every other request; `None` for an ordinary request.
    pub reserve: Option<Reserve>,
}

/// Cores a machine sets aside for one kind of command, which the scheduler never grants to any
/// other request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reserve {
    /// The build checks of a tip round, which say whether the `staging` tip compiles:
    /// `tip_build_cores` on the machine. Served from the reserve first, and ahead of every
    /// class for the rest of what they ask for.
    TipBuild,
    /// The other builds and checks a tip round runs before `master` moves. They take whatever
    /// of `tip_build_cores` no build check holds, and the rest of what they ask for in their
    /// own class. One that finds none of those cores free takes the next free shared core.
    TipRound,
    /// A scheduled platform sweep of `master` that is overdue. It may use cores of
    /// `tip_build_cores` that the round leaves, one to start with, and gives back at once any
    /// more it grew into.
    Sweep,
    /// One CPU loan to a scheduled audit. The time balance limits its frequency.
    /// A repair may stop it without taking cores from the tip reserve.
    Audit,
    /// A nightly exploration in a cloud container. The container runs nothing else, so one
    /// command may hold every core the scheduler shares, past the two thirds it lends others.
    Container,
    /// A lint check that a landing's gate runs beside its listing, or a build it needs. No cores
    /// are set aside for it. It goes ahead of the same landing's [`Self::LandingListing`]
    /// commands, and together they hold no more cores than one command may.
    LandingLint,
    /// A command or build for the listing that a landing's lint checks run beside.
    LandingListing,
}

impl Reserve {
    /// The cores to ask for to get as many as the reserve allows: the scheduler grants no more
    /// than the machine has.
    pub const EVERY_CORE: u32 = 256;

    /// Whether the command draws on `tip_build_cores`.
    pub fn is_tip(self) -> bool {
        matches!(self, Self::TipBuild | Self::TipRound | Self::Sweep)
    }
}

/// The command a build is made for: its class, ticket and session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildFor {
    pub class: Class,
    pub ticket: Option<TicketId>,
    pub session: Option<SessionId>,
    /// Build again even when the last build of the same inputs failed and that failure is
    /// remembered, as `ignite check --rerun` and `ignite test --rerun` ask.
    pub retry_failure: bool,
    /// The reserve the build's command may draw on, as the command it is made for may.
    pub reserve: Option<Reserve>,
    /// The most cores the build of an overdue scheduled sweep may use; one when unset. Other
    /// builds ignore it (see [`BuildFor::sweep`]).
    pub sweep_cores: Option<u32>,
    /// The check family whose checks or listing need the build, when one family asked for it.
    /// A tip round charges the build's time to that family. The daemon never sends it to a
    /// verb process: a build that a verb process asks for has none.
    pub family: Option<String>,
}

impl BuildFor {
    /// The most cores the build may use when it is for an overdue scheduled sweep: `idle` work
    /// that runs on the tip reserve. `None` for any other build.
    pub fn sweep(&self) -> Option<u32> {
        (self.class == Class::Idle && self.reserve == Some(Reserve::Sweep))
            .then(|| self.sweep_cores.unwrap_or(1))
    }
}
