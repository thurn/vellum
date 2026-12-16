//! The queue of a train generation's portable batches, which any canonical host or helper
//! (`[train] helpers`) may take.
//!
//! On December 16, train 3's one macOS host ran every one of its 336,037 required checks,
//! while another Mac sat idle. A portable check (one whose family runs the same on every
//! platform, so its result key names no platform) gives the same verdict wherever it runs, so
//! the hub now leases each generation's portable batches to whichever roster host asks.
//!
//! The canonical host that owns a portable family's obligations (see
//! `Config::portable_verifier`) cuts the family into batches as it always has, in the
//! generation's run order, and publishes them with [`super::Action::PortableQueue`]. Its own
//! claims of those batches then go through the queue too. A helper asks with
//! [`super::Action::PortableTake`] and is handed the first batch in run order that nobody
//! holds and nobody has finished, renews the lease while the batch runs, and reports it done.
//! A lease lasts [`LEASE_SECONDS`]. One that is not renewed lapses, and its batch goes back to
//! the queue, so a helper that goes offline mid-batch costs the train at most that long.
//!
//! The obligations stay in the owner's evidence. A helper's runs store their results under the
//! exact result key like any other run, and the owner's next round finds them by lookup, as it
//! finds any stored pass for the same inputs.

use serde::{Deserialize, Serialize};

use super::Pin;
use crate::protocol::hub::ResultKey;
use crate::time::Timestamp;

/// How long a portable batch's lease lasts without a renewal: 10 minutes. A holder renews it
/// every five minutes while the batch runs, so one failed renewal does not lose it.
pub const LEASE_SECONDS: f64 = 10.0 * 60.0;

/// One batch of a portable family, numbered as the owner's round cuts the family, so the
/// owner's own claim of `(family, batch)` names the same row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Batch {
    pub family: String,
    pub batch: u32,
    /// The batch's place in the generation's run order: lower runs first.
    pub rank: u32,
    pub checks: Vec<ResultKey>,
}

/// A batch the hub leased to the asking machine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grant {
    pub pin: Pin,
    pub batch: Batch,
    pub expires_at: Timestamp,
}

/// The hub's answer to a portable request.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reply {
    /// For [`super::Action::PortableTake`] and [`super::Action::PortableRenew`]: the lease, or
    /// `None` when no batch is free for the machine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub granted: Option<Grant>,
    /// The batches of the generation that no machine has finished.
    pub open: u32,
}
