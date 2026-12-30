// Generated from the card store by `just card header`: notes go below the end marker.
//! Bravado {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 for each other creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Other creature you control": "other" leaves out the enchanted creature, and "you" is the
/// Aura's controller.
static OTHERS: Amount = Amount::Count(&Objects::ExceptThose(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]))));

pub static CARD: CardDef = Printed::Bravado
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(&OTHERS, &OTHERS)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
