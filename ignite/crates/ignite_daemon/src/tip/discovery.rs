//! Which regression families to list in a round.

use std::collections::BTreeSet;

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
}

impl FamilyFilter<'_> {
    pub(crate) fn includes(self, name: &str, builds: bool) -> bool {
        match self {
            Self::All => true,
            Self::Required(required) => builds || required.contains(name),
            Self::Optional { required, .. } => !builds && !required.contains(name),
        }
    }
}
