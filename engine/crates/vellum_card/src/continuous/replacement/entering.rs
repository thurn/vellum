//! Common entering and turn-skipping [`Replacement`] constructors.

use super::{Replaced, Replacement, Rewrite};
use crate::effect::Players;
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

    /// "If [an object] would enter the battlefield ..., it enters under [player's] control instead"
    /// ([`Rewrite::EntersUnder`]), "you" being the controller of the spell or ability that started
    /// it. It is started by [`crate::Effect::ReplaceUntil`] and never a static ability. Under whose
    /// control the object would enter is a part of the filter, read of the object as it would exist
    /// on the battlefield: "under an opponent's control" is [`Filter::Whose`] of
    /// [`Players::EachOpponent`]. It applies to an object that enters by any means, a token among
    /// them, and before every other replacement of how it enters ([CR 616.1b]): "If any of the
    /// replacement and/or prevention effects would modify under whose control an object would enter
    /// the battlefield, one of them must be chosen." (Gather Specimens)
    ///
    /// [CR 616.1b]: https://yawgatog.com/resources/magic-rules/#R6161b
    pub const fn enter_under(objects: &'static Filter, player: Players) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::EntersUnder(player),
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
