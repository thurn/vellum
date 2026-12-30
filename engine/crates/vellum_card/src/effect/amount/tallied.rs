//! Amounts that are a tally of what players did: spells cast and cards drawn.

use super::Amount;
use crate::effect::{Players, Span, Tally};
use crate::filter::Filter;

impl Amount {
    /// "The number of spells [players] cast this turn", or of several players, their total. A spell
    /// counts from the moment it becomes cast ([CR 601.2i]): "the spell becomes cast." Kept only in
    /// a game with a card that reads it (`vellum_kernel`'s `Count`).
    ///
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    #[allow(non_snake_case)]
    pub const fn SpellsCast(players: Players) -> Self {
        Self::Tally(players, Tally::SpellsCast, Span::ThisTurn)
    }

    /// Spells these players have cast since the game began, including countered spells.
    #[allow(non_snake_case)]
    pub const fn SpellsCastThisGame(players: Players) -> Self {
        Self::Tally(players, Tally::SpellsCast, Span::ThisGame)
    }

    /// "The number of cards [players] drew this turn", or of several players, their total
    /// ([CR 121.1]): "A player draws a card by putting the top card of their library into their
    /// hand." A draw that was replaced never happened and does not count ([CR 614.6]): "If an event
    /// is replaced, it never happens."
    ///
    /// [CR 121.1]: https://yawgatog.com/resources/magic-rules/#R1211
    /// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
    #[allow(non_snake_case)]
    pub const fn CardsDrawn(players: Players) -> Self {
        Self::Tally(players, Tally::CardsDrawn, Span::ThisTurn)
    }

    /// "The total power of [creatures] that died this turn", whoever controlled them
    /// ([`Tally::PowerDied`]): those that died earlier in the turn, and those that an earlier
    /// instruction of the same spell or ability destroyed.
    #[allow(non_snake_case)]
    pub const fn PowerDiedThisTurn(creatures: &'static Filter) -> Self {
        Self::Tally(
            Players::EachPlayer,
            Tally::PowerDied(creatures),
            Span::ThisTurn,
        )
    }
}
