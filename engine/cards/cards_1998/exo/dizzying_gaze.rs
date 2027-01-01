// Generated from the card store by `just card header`: notes go below the end marker.
//! Dizzying Gaze {R}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! {R}: Enchanted creature deals 1 damage to target creature with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DizzyingGaze
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::activated(Cost::mana(mana("{R}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                from: Objects::AttachedTo,
                to: &Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            })),
    ])
    .card();
