//! Which regression families to list in a round.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::time::Timestamp;

/// The regression families a round lists in one phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListingPhase {
    All,
    /// Build families that can be listed here, including checks keyed for other platforms.
    Build,
    /// Build families that need a listing published by a peer.
    PeerBuild,
    Other,
}

impl ListingPhase {
    pub(crate) fn includes(self, builds: bool) -> bool {
        match self {
            Self::All => true,
            Self::Build | Self::PeerBuild => builds,
            Self::Other => !builds,
        }
    }
}

/// A timed train lists the families that could hold it past its deadline first.
/// Apply the same partition to the candidate manifest and to tree selection.
#[derive(Clone, Copy)]
pub enum FamilyFilter<'a> {
    All,
    Required(&'a BTreeSet<String>),
    Optional {
        required: &'a BTreeSet<String>,
        deadline: Timestamp,
    },
    /// Every family, but each one named here only for the files given, unless a whole listing of
    /// it is kept. A sweep of `master` passes the files edited since it last listed the family
    /// whole (see `train/whole.rs`).
    Edited(&'a BTreeMap<String, Vec<String>>),
}

impl FamilyFilter<'_> {
    pub(crate) fn includes(self, name: &str, builds: bool) -> bool {
        match self {
            Self::All | Self::Edited(_) => true,
            Self::Required(required) => builds || required.contains(name),
            Self::Optional { required, .. } => !builds && !required.contains(name),
        }
    }
}
