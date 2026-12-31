// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrionette {1}{B}
//! Creature — Skeleton, 1/1
//!
//! {2}{B}{B}: Exile this card and target creature unless that creature's controller pays {2}.
//! Activate only if this card is in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH: Objects = Objects::And(&Objects::ThisIn(Zone::Graveyard), &target());

pub static CARD: CardDef = Printed::Carrionette
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}{B}")))
        .in_graveyard()
        .target(&TargetSpec::creature())
        .effect(&unless_pays(
            &exile(BOTH),
            controller_of(target()),
            mana("{2}"),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
