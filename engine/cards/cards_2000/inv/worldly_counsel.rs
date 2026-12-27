// Generated from the card store by `just card header`: notes go below the end marker.
//! Worldly Counsel {1}{U}
//! Instant
//!
//! Domain — Look at the top X cards of your library, where X is the number of basic land types
//! among lands you control. Put one of those cards into your hand and the rest on the bottom of
//! your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorldlyCounsel
    .abilities(&[Ability::spell().where_x().effect(&dig_looking(
        you(),
        Amount::Distinct(
            Quality::BasicLandType,
            &permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
        ),
        taken_into_hand(1),
        LibraryRest::Bottom(LibraryOrder::Any),
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
