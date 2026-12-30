// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Twilight {1}{B}{R}
//! Enchantment
//!
//! At the beginning of each player's end step, if no creatures attacked this turn, that player
//! sacrifices a creature of their choice that they controlled since the beginning of the turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonTwilight
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::EachPlayer,
                    Tally::CreaturesAttacked,
                    Span::ThisTurn,
                ),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sacrifice_chosen(
                that_player(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::CameUnderControlThisTurn),
                ]),
                1,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
