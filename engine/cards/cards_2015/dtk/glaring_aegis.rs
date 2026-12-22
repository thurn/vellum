// Generated from the card store by `just card header`: notes go below the end marker.
//! Glaring Aegis {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap target creature an opponent controls.
//! Enchanted creature gets +1/+3.
// End of the generated card header.
// Phase draft c7422b79c480: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlaringAegis
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::Tap(target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 3)],
        }),
    ])
    .card();
