// Generated from the card store by `just card header`: notes go below the end marker.
//! Chromatic Sphere {1}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Add one mana of any color. Draw a card. (Activate only as an
//! instant.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChromaticSphere
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[
                add_mana_of_one_color(you(), Amount::Fixed(1)),
                draw(you(), 1),
            ]),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
