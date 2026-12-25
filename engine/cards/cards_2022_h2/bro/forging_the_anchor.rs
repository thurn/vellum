// Generated from the card store by `just card header`: notes go below the end marker.
//! Forging the Anchor {2}{U}
//! Sorcery
//!
//! Look at the top five cards of your library. You may reveal any number of artifact cards from
//! among them and put the revealed cards into your hand. Put the rest on the bottom of your library
//! in a random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgingTheAnchor
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        5,
        &Choose {
            count: u8::MAX,
            up_to: true,
            filter: Filter::Types(Types::ARTIFACT),
            to: PutTo::Hand { reveal: true },
            different: None,
        },
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And, Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
