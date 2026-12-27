//! Which of a player's card draws an ability is about.

use super::{Replaced, Replacement, Rewrite};
use crate::effect::Players;

/// Which of a player's draws a replacement or triggered ability listens for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Draws {
    /// Every card drawn, or every would-be draw for a replacement effect.
    Each,
    /// Every card but the first one they draw in each of their draw steps
    /// ([CR 504.1](https://yawgatog.com/resources/magic-rules/#R5041)): "First, the active
    /// player draws a card." A draw that was replaced was never made, so the first card they
    /// do draw in their draw step is that first one.
    ExceptFirstInDrawStep,
    /// Only the first card they draw in each of their draw steps, which
    /// [`Draws::ExceptFirstInDrawStep`] leaves out: "your first card during each of your draw
    /// steps". A card drawn in the upkeep is not that one, and neither is one drawn in another
    /// player's draw step. If the step's own draw is skipped or replaced, the next card they
    /// draw in that step is.
    FirstInDrawStep,
    /// Only the player's `n`th card drawn this turn, counting from 1: "your third card each
    /// turn". A draw that was replaced was never made (see
    /// [CR 614.6](https://yawgatog.com/resources/magic-rules/#R6146)): "If an event is
    /// replaced, it never happens." So it is not counted, and the next card they do draw is
    /// the one it would have been. Of a draw of several cards, only the `n`th
    /// ([CR 121.2](https://yawgatog.com/resources/magic-rules/#R1212)): "If a player is
    /// instructed to draw multiple cards, that player performs that many individual card
    /// draws."
    Nth(u8),
    /// Each of the player's first `n` cards drawn this turn: "your first or second card each
    /// turn" (Lady Octopus, Inspired Inventor). They are counted as [`Draws::Nth`] counts them,
    /// and a draw of two cards holds both.
    FirstTo(u8),
    /// A draw caused by a cycling ability of another nonland card
    /// ([CR 702.29a](https://yawgatog.com/resources/magic-rules/#R70229a)): "Cycling is an
    /// activated ability that functions only while the card with cycling is in a player's hand.
    /// 'Cycling [cost]' means '[Cost], Discard this card: Draw a card.'" In the replacement's
    /// body, [`crate::Objects::TriggeredOn`] is the cycled card. Unpredictable Cyclone.
    FromCyclingOtherNonland,
}

impl Replacement {
    /// "If [players] would draw a card, they may instead [the ability's body]"
    /// ([`Rewrite::MayInstead`]).
    pub const fn may_replace_draws(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::Draw(players, Draws::Each),
            rewrite: Rewrite::MayInstead,
        }
    }

    /// Dredge N ([CR 702.52a]): "Dredge is a static ability that functions only while the
    /// card with dredge is in a player's graveyard. 'Dredge N' means 'As long as you have at
    /// least N cards in your library, if you would draw a card, you may instead mill N cards
    /// and return this card from your graveyard to your hand.'"
    ///
    /// [CR 702.52a]: https://yawgatog.com/resources/magic-rules/#R70252a
    pub const fn dredge(n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Draw(Players::You, Draws::Each),
            rewrite: Rewrite::Dredge(n),
        }
    }
}
