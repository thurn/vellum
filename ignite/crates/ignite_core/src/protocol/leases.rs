//! Named, expiring leases: the bodies and answers of `POST /leases/<name>`.

use serde::{Deserialize, Serialize};

use crate::ids::Seq;
use crate::time::Timestamp;

/// How long a landing's turn may last, in seconds: how long it may hold the integration
/// branch's lease through its checks. The landing stops its checks then. Every other landing
/// waits meanwhile, so the hub also ends a turn that goes on [`TURN_GRACE_S`] longer.
pub const TURN_LIMIT_S: f64 = 4.0 * 60.0;

/// How long after [`TURN_LIMIT_S`] the hub ends a turn. A turn whose checks passed just in time
/// pushes within this, and one that was cut off has given the lease back.
pub const TURN_GRACE_S: f64 = 60.0;

/// The lease that landings of Ignite's own source once took one after another. A landing that
/// still runs that Ignite asks for it and goes on without it when the hub answers 404.
pub const RETIRED_RELEASE_QUEUE: &str = "release-queue";

/// One session waiting for a lease. The hub keeps them in the order in which they get it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LeaseWaiter {
    pub holder: String,
    #[serde(default)]
    pub machine: Option<String>,
    pub since: Timestamp,
    /// How many passes the waiting landing has lost (see [`LeaseOp::Acquire`]).
    #[serde(default)]
    pub lost: u32,
    /// Whether it is a landing whose checks have passed and that needs the lease only to push.
    #[serde(default)]
    pub pushes: bool,
    /// How many seconds it expects its next recheck to take, the `recheck_s` of its payload.
    /// `None` when it has no estimate.
    #[serde(default)]
    pub recheck_s: Option<f64>,
    /// How many short turns have gone ahead of it (see the hub's lease queue).
    #[serde(default)]
    pub passed: u32,
}

/// A named, expiring lease.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lease {
    pub name: String,
    pub holder: String,
    pub machine: String,
    pub expires_at: Timestamp,
    #[serde(default)]
    pub payload: serde_json::Value,
    #[serde(default)]
    pub waiters: Vec<LeaseWaiter>,
}

/// The body of `POST /leases/<name>`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum LeaseOp {
    Acquire {
        holder: String,
        ttl_s: u64,
        #[serde(default)]
        payload: Option<serde_json::Value>,
        #[serde(default)]
        no_queue: bool,
        /// How many passes the asking landing has lost to a moved tip or a lost lease. Of the
        /// waiters, the one that has lost the most takes the lease next. Given, the hub also
        /// keeps how long the lease is held (`lease_holds`). Holders that are no landing leave
        /// it out.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lost: Option<u32>,
    },
    Renew {
        holder: String,
        ttl_s: u64,
        #[serde(default)]
        payload: Option<serde_json::Value>,
        #[serde(default)]
        if_revision: Option<String>,
    },
    Release {
        holder: String,
        #[serde(default)]
        if_revision: Option<String>,
    },
}

/// Who holds a lease that could not be taken.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaseBusy {
    pub holder: Option<String>,
    pub expires_at: Option<Timestamp>,
    #[serde(default)]
    pub position: Option<u32>,
    #[serde(default)]
    pub seq: Option<Seq>,
    /// What the holder said about itself, while its lease has not expired; null otherwise.
    #[serde(default)]
    pub payload: serde_json::Value,
}

/// The answer to a lease operation: the lease (200) or who holds it (409).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LeaseReply {
    Held(Lease),
    Busy(LeaseBusy),
}
