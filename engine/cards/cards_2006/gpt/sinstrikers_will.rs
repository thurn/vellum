// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinstriker's Will {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: This creature deals damage equal to its power to target attacking
//! or blocking creature."
// End of the generated card header.
// Provisional (unread 4b03398144f6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinstrikersWill
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Power(Objects::This),
        })])
    .card();
