// Generated from the card store by `just card header`: notes go below the end marker.
//! Commune with Beavers {G}
//! Sorcery
//!
//! Look at the top three cards of your library. You may reveal an artifact, creature, or land card
//! from among them and put it into your hand. Put the rest on the bottom of your library in any
//! order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommuneWithBeavers
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        3,
        &Choose {
            count: 1,
            up_to: true,
            filter: Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ]),
            to: PutTo::Hand { reveal: true },
            different: None,
        },
        LibraryRest::Bottom(LibraryOrder::Any),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
