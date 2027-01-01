// Generated from the card store by `just card header`: notes go below the end marker.
//! Piercing Exhale {1}{G}
//! Instant
//!
//! As an additional cost to cast this spell, you may behold a Dragon. (You may choose a Dragon you
//! control or reveal a Dragon card from your hand.)
//! Target creature you control deals damage equal to its power to target creature or planeswalker.
//! If a Dragon was beheld, surveil 2.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiercingExhale
    .casting(&[CastingOption::Additional {
        cost: ManaCost::NONE,
        parts: &[CostPart::behold(&Filter::Subtype(Subtype::Dragon))],
    }])
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ])),
        ])
        .effect(&sequence(&[
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            }),
            if_then(Condition::Paid(CastingKind::Additional), &surveil(you(), 2)),
        ]))])
    .card();
