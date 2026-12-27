//! `GET /machines/versions`: the Ignite commit the hub and each machine runs, which
//! `ignite status` and `ignite wait deploy-<commit>` compare with the release branch, and the
//! compilers each machine has, which `ignite land` reads before it lands a new compiler pin.

use serde::{Deserialize, Serialize};

use crate::fleet::MachineState;
use crate::ids::MachineId;
use crate::time::Timestamp;
use crate::toolchain::Installed;

/// The hub's answer to `GET /machines/versions`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetVersions {
    /// The Ignite commit the hub runs, as its heartbeat replies report it. Empty when the hub
    /// never recorded one, as a hub run from an unstored executable does.
    pub hub_version: String,
    /// Every registered machine, by name.
    pub machines: Vec<MachineVersion>,
}

/// One machine, as its last heartbeat reported it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineVersion {
    pub machine: MachineId,
    /// The hostname.
    pub name: String,
    /// The Ignite commit the machine's daemon runs.
    pub version: String,
    /// When the hub last heard from the machine.
    pub last_seen: Timestamp,
    /// The operator's setting for the machine.
    #[serde(default)]
    pub state: MachineState,
    /// When the hub sets the machine back to `active` by itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_until: Option<Timestamp>,
    /// The compiler releases installed on the machine. `None` until its daemon reports them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toolchains: Option<Vec<Installed>>,
}
