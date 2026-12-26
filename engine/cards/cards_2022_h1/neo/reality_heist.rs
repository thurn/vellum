// Generated from the card store by `just card header`: notes go below the end marker.
//! Reality Heist {5}{U}{U}
//! Instant
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Look at the top seven cards of your library. You may reveal up to two artifact cards from among
//! them and put them into your hand. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealityHeist
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::spell().effect(&dig_choose(
            you(),
            7,
            &Choose {
                count: 2,
                up_to: true,
                filter: Filter::Types(Types::ARTIFACT),
                to: PutTo::Hand { reveal: true },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
