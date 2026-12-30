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
    /// The first card they would draw each turn other than the first one they draw in each of their
    /// draw steps ([`Draws::ExceptFirstInDrawStep`]): "The first time you would draw a card each
    /// turn except the first card you draw during each of your draw steps" (Reed Richards,
    /// Smartest Man). It counts the times a draw would have happened, replaced or not, so a
    /// replacement that comes later in the turn than such a draw replaces none that turn. Only a
    /// replacement may ask for it.
    FirstExceptDrawStepFirst,
    /// The first card they would draw each turn, that of their draw step included: "The first time you
    /// would draw a card each turn" (Scion of Halaster). It counts the times a draw would have happened,
    /// as [`Draws::FirstExceptDrawStepFirst`] does. Only a replacement may ask for it.
    FirstEachTurn,
    /// A draw caused by a cycling ability of another nonland card
    /// ([CR 702.29a](https://yawgatog.com/resources/magic-rules/#R70229a)): "Cycling is an
    /// activated ability that functions only while the card with cycling is in a player's hand.
    /// 'Cycling [cost]' means '[Cost], Discard this card: Draw a card.'" In the replacement's
    /// body, [`crate::Objects::TriggeredOn`] is the cycled card. Unpredictable Cyclone.
    FromCyclingOtherNonland,
}

impl Replacement {
    /// "The first time [players] would draw a card each turn except the first card they draw during
    /// each of their draw steps, [the ability's body] instead." ([`Draws::FirstExceptDrawStepFirst`])
    pub const fn first_draw_except_draw_step_first(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::Draw(players, Draws::FirstExceptDrawStepFirst),
            rewrite: Rewrite::Instead,
        }
    }

    /// "The first time [players] would draw a card each turn, instead [the ability's body]"
    /// ([`Draws::FirstEachTurn`]).
    pub const fn first_draw_each_turn(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::Draw(players, Draws::FirstEachTurn),
            rewrite: Rewrite::Instead,
        }
    }

    /// "If [players] would draw a card, they may instead [the ability's body]"
    /// ([`Rewrite::MayInstead`]).
    pub const fn may_replace_draws(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::Draw(players, Draws::Each),
            rewrite: Rewrite::MayInstead,
        }
    }

    /// "If an opponent would draw two or more cards, instead you and that player each draw a card."
    /// It replaces one opponent's whole instruction before any card is drawn ([CR 121.2a]): "This
    /// modification occurs before considering any of the individual card draws." So two
    /// instructions to draw one card are not replaced, and one to draw two is. Alms Collector.
    ///
    /// [CR 121.2a]: https://yawgatog.com/resources/magic-rules/#R1212a
    pub const fn splits_opponent_draws() -> Replacement {
        Replacement {
            replaces: Replaced::DrawOfAny(Players::EachOpponent),
            rewrite: Rewrite::SplitOpponentDraw,
        }
    }

    /// "[Players] draw cards from the bottom of [their] library rather than the top"
    /// ([`Rewrite::DrawFromBottom`]). Each of their draws is still a draw in every other way
    /// ([CR 614.1a]): "Effects that use the word “instead” are replacement effects." These words
    /// have none, so the ability never replaces the drawing of a card, and no player is asked
    /// whether it or a replacement of the draw applies first. River Song.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn draws_from_bottom(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::Draw(players, Draws::Each),
            rewrite: Rewrite::DrawFromBottom,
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
