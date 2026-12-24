// Generated from the card store by `just card header`: notes go below the end marker.
//! Witness Protection {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature loses all abilities and is a green and white Citizen creature with base power
//! and toughness 1/1 named Legitimate Businessperson. (It loses all other colors, card types,
//! creature types, and names.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PROTECTED: LayerSpec = LayerSpec {
    affected: Objects::AttachedTo,
    condition: None,
    modifications: &[
        Modification::LoseAllAbilities,
        Modification::SetColors(Colors::GREEN.union(Colors::WHITE)),
        Modification::SetTypes(Types::CREATURE),
        Modification::SetSubtype(Subtype::Citizen),
        Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
        Modification::SetName("Legitimate Businessperson"),
    ],
};

pub static CARD: CardDef = Printed::WitnessProtection
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&PROTECTED),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
