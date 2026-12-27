// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge of Fleets {5}{U}{U}
//! Creature — Kraken, 6/6
//!
//! When this creature enters, return each creature your opponents control with toughness X or less
//! to its owner's hand, where X is the number of Islands you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourgeOfFleets
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
            Filter::stat(
                Stat::Toughness,
                Comparison::AtMost,
                StatValue::Amount(&Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Whose(&Players::You),
                ])))),
            ),
        ]))))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
