//! What replaces where a discarded card goes: a permanent for the cards its controller discards,
//! and a card for itself.

use super::{Replaced, Replacement, Rewrite};
use crate::counter::CounterKind;
use crate::ids::Zone;

impl Replacement {
    /// "If a spell or ability an opponent controls causes you to discard a card, you may reveal
    /// that card and put it on top of your library instead of putting it anywhere else"
    /// ([CR 614.1a]): "Effects that use the word “instead” are replacement effects." The
    /// card is still discarded, so abilities that trigger on a discard see it. "Anywhere else"
    /// also replaces the exile of madness. A cost the player pays for a spell or ability of
    /// their own, and the discard of the cleanup step, are caused by no opponent. Nephalia
    /// Academy.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const DISCARDED_TO_LIBRARY_TOP: Replacement = Replacement {
        replaces: Replaced::ControllerDiscardsByOpponent,
        rewrite: Rewrite::MayRevealToLibraryTop,
    };

    /// "If an effect causes you to discard a card, discard it, but you may put it on top of
    /// your library instead of into your graveyard" ([CR 614.1a]): "Effects that use the word
    /// “instead” are replacement effects." A discard that pays a cost is not an effect's. The
    /// card is not revealed. Library of Leng.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const EFFECT_DISCARD_TO_LIBRARY_TOP: Replacement = Replacement {
        replaces: Replaced::ControllerDiscardsByEffect,
        rewrite: Rewrite::EffectDiscardToTop,
    };

    /// "If a spell or ability an opponent controls causes you to discard this card, put it onto
    /// the battlefield with N [kind] counters on it instead of putting it into your graveyard"
    /// ([CR 614.1a]): "Effects that use the word “instead” are replacement effects." It is
    /// [`crate::Ability::discarded_onto_battlefield`] with counters, so the card's ability says
    /// `.in_hand()` too. Dodecapod.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn discarded_onto_battlefield_with(kind: CounterKind, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::DiscardedByOpponent,
            rewrite: Rewrite::ToZoneWithCounters(Zone::Battlefield, kind, n),
        }
    }
}
