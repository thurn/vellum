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

/// Families whose whole listing is costly, each with the files a round lists it for unless a
/// whole listing of it is kept (see `train/whole.rs`).
#[derive(Clone, Copy)]
pub struct Narrowed<'a> {
    pub edited: &'a BTreeMap<String, Vec<String>>,
    /// Whether to list the groups of the checks the round must name beside the edited files: a
    /// train's witnesses and the checks of open regressions. A train's round does, and a sweep
    /// of `master` does not.
    pub required: bool,
}

/// A timed train lists the families that could hold it past its deadline first.
/// Apply the same partition to the candidate manifest and to tree selection.
#[derive(Clone, Copy)]
pub enum FamilyFilter<'a> {
    /// Keep the phase and deadline, skipping only failures already proved on this pin.
    Except(&'a FamilyFilter<'a>, &'a BTreeSet<String>),
    All,
    Required(&'a BTreeSet<String>, Option<Narrowed<'a>>),
    Optional {
        required: &'a BTreeSet<String>,
        deadline: Timestamp,
        narrowed: Narrowed<'a>,
    },
    /// Every family, the costly ones narrowed.
    Edited(Narrowed<'a>),
}

impl<'a> FamilyFilter<'a> {
    pub(crate) fn deadline(self) -> Option<Timestamp> {
        match self {
            Self::Except(filter, _) => filter.deadline(),
            Self::Optional { deadline, .. } => Some(deadline),
            _ => None,
        }
    }

    /// The families this round lists only in part.
    pub(crate) fn narrowed(self) -> Option<Narrowed<'a>> {
        match self {
            Self::Except(filter, _) => filter.narrowed(),
            Self::All => None,
            Self::Required(_, narrowed) => narrowed,
            Self::Optional { narrowed, .. } | Self::Edited(narrowed) => Some(narrowed),
        }
    }

    /// Whether a sweep of the deferred checks at `master` lists by this filter, with or without
    /// the families it leaves to its next round. No train round's filter does.
    pub(crate) fn sweeps_master(self) -> bool {
        match self {
            Self::Except(filter, _) => filter.sweeps_master(),
            Self::Edited(narrowed) => !narrowed.required,
            Self::All | Self::Required(..) | Self::Optional { .. } => false,
        }
    }

    pub(crate) fn includes(self, name: &str, builds: bool) -> bool {
        match self {
            Self::Except(filter, stopped) => {
                !stopped.contains(name) && filter.includes(name, builds)
            }
            Self::All | Self::Edited(_) => true,
            Self::Required(required, _) => builds || required.contains(name),
            Self::Optional { required, .. } => !builds && !required.contains(name),
        }
    }
}
