// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Vengeance {B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, put a +1/+1 counter on target creature you control.
//! Enchanted creature gets -1/-1.
// End of the generated card header.
// Phase draft 8f4b62a40f4a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestralVengeance
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
    ])
    .card();
