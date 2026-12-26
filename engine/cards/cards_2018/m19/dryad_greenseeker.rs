// Generated from the card store by `just card header`: notes go below the end marker.
//! Dryad Greenseeker {1}{G}
//! Creature — Dryad, 1/3
//!
//! {T}: Look at the top card of your library. If it's a land card, you may reveal it and put it
//! into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DryadGreenseeker
    .abilities(&[Ability::activated(Cost::TAP).effect(&dig_choose(
        you(),
        1,
        &Choose {
            count: 1,
            up_to: true,
            filter: Filter::Types(Types::LAND),
            to: PutTo::Hand { reveal: true },
            different: None,
        },
        LibraryRest::Top,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
