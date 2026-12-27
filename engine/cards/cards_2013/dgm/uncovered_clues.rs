// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncovered Clues {2}{U}
//! Sorcery
//!
//! Look at the top four cards of your library. You may reveal up to two instant and/or sorcery
//! cards from among them and put the revealed cards into your hand. Put the rest on the bottom of
//! your library in any order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UncoveredClues
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        4,
        &Choose {
            count: 2,
            up_to: true,
            filter: Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            to: PutTo::Hand { reveal: true },
            different: None,
        },
        LibraryRest::Bottom(LibraryOrder::Any),
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And, Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
