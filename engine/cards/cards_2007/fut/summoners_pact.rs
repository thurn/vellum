// Generated from the card store by `just card header`: notes go below the end marker.
//! Summoner's Pact {0}
//! Instant
//!
//! Search your library for a green creature card, reveal it, put it into your hand, then shuffle.
//! At the beginning of your next upkeep, pay {2}{G}{G}. If you don't, you lose the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummonersPact
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                ]),
                Found::RevealToHand,
            ),
            delay(1),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&unless_pays(&lose_game(you()), you(), mana("{2}{G}{G}"))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
