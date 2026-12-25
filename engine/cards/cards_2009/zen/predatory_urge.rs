// Generated from the card store by `just card header`: notes go below the end marker.
//! Predatory Urge {3}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: This creature deals damage equal to its power to target creature.
//! That creature deals damage equal to its power to this creature."
// End of the generated card header.
// Provisional (unread 442256a6a9fc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredatoryUrge
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::This),
            },
            damage_from(
                target(),
                &Recipients::Permanents(this()),
                Amount::Power(target()),
            ),
        ]))])
    .card();
