// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Nexus
//! Land
//!
//! This land is every nonbasic land type. (Nonbasic land types include Cave, Desert, Gate, Lair,
//! Locus, Mine, Power-Plant, Sphere, Tower, and Urza's.)
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarNexus
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddEveryNonbasicLandType],
        })
        .everywhere(),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
