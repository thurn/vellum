// Generated from the card store by `just card header`: notes go below the end marker.
//! Lead the Stampede {2}{G}
//! Sorcery
//!
//! Look at the top five cards of your library. You may reveal any number of creature cards from
//! among them and put the revealed cards into your hand. Put the rest on the bottom of your library
//! in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeadTheStampede
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        5,
        &Choose {
            count: u8::MAX,
            up_to: true,
            filter: Filter::Types(Types::CREATURE),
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
