//! Instructions for [`crate::Effect::Keep`].

use crate::{Filter, Players, Types};

/// Choose permanents to keep and sacrifice or destroy the rest.
#[derive(Clone, Copy, Debug)]
pub enum KeepEffect {
    /// Choose any number with total power at most the limit, then sacrifice the rest.
    ByPower {
        players: Players,
        among: Filter,
        limit: u8,
    },
    /// "Chooses up to two creatures, then sacrifices the rest" (`keep_up_to_sacrifice_rest`).
    UpTo {
        player: Players,
        filter: Filter,
        count: u8,
    },
    /// "Each player chooses three permanents they control, then sacrifices the rest".
    Exactly {
        players: Players,
        among: Filter,
        count: u8,
    },
    /// Each player keeps one permanent of `among` per type in `types`, then sacrifices the rest.
    ByType {
        players: Players,
        among: Filter,
        types: &'static [Types],
        chosen_by_you: bool,
    },
    /// [`KeepEffect::ByType`], destroying the rest instead (see CR 701.8a).
    DestroyRestByType {
        players: Players,
        among: Filter,
        types: &'static [Types],
        chosen_by_you: bool,
    },
}
