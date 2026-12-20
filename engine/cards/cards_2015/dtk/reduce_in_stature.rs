// Generated from the card store by `just card header`: notes go below the end marker.
//! Reduce in Stature {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has base power and toughness 0/2.
// End of the generated card header.
// Phase draft e60e3cb3c573: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReduceInStature
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetBasePt(
                &Amount::Fixed(0),
                &Amount::Fixed(2),
            )],
        }),
    ])
    .card();
