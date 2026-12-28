// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpha Status {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 for each other creature on the battlefield that shares a creature
//! type with it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other creature on the battlefield that shares a creature type with it": "it" is the
/// enchanted creature, the one getting the bonus, which [`Objects::Those`] names.
static ITS_KIN: Amount = Amount::Count(&Objects::ExceptThose(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::SharesCreatureTypeWithObjects(&Objects::Those),
]))));

pub static CARD: CardDef = Printed::AlphaStatus
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Times(2, &ITS_KIN),
                &Amount::Times(2, &ITS_KIN),
            )],
        }),
    ])
    .card();
