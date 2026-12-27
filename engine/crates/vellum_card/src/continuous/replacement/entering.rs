//! Common entering and turn-skipping [`Replacement`] constructors.

use super::{Replaced, Replacement, Rewrite};
use crate::filter::Filter;

impl Replacement {
    /// "This enters tapped."
    pub const ENTERS_TAPPED: Replacement = Replacement::this_enters(Rewrite::EntersTapped);

    /// "[Objects] enter tapped", from a permanent already on the battlefield.
    pub const fn enter_tapped(objects: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::EntersTapped,
        }
    }

    /// "This enters prepared" (see CR 723.3a).
    pub const ENTERS_PREPARED: Replacement = Replacement::this_enters(Rewrite::EntersPrepared);

    /// "If it's neither day nor night, it becomes day as this creature enters"
    /// ([`Rewrite::BecomesDay`]): Firmament Sage's and Brimstone Vandal's.
    pub const BECOMES_DAY_AS_ENTERS: Replacement = Replacement::this_enters(Rewrite::BecomesDay);

    /// If you would begin your turn while this permanent is tapped, you may skip that turn
    /// instead. If you do, untap this permanent.
    pub const SKIP_TURN_TO_UNTAP: Replacement = Replacement {
        replaces: Replaced::BeginTurn,
        rewrite: Rewrite::MaySkipTurnToUntap,
    };
}
