//! A supervised command and the CPU reserve it may draw on.
use crate::ids::{TicketId, TreeId};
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
    /// The build checks of a tip round, which decide whether the green branch moves:
    /// `tip_build_cores` on the machine. Served from the reserve first, and ahead of every
    /// class for the rest of what they ask for.
    TipBuild,
    /// The other builds and checks a tip round runs before `master` moves. They take whatever
    /// of `tip_build_cores` no build check holds, and the rest of what they ask for in their
    /// own class.
    TipRound,
}
