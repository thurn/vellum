// Generated from the card store by `just card header`: notes go below the end marker.
//! Hulk's Thunderclap {1}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, you may behold a Gamma creature. (You may choose a
//! Gamma creature you control or reveal a Gamma creature card from your hand.)
//! Target creature you control deals damage equal to its power to another target creature. If this
//! spell's additional cost was paid, destroy target noncreature artifact or noncreature
//! enchantment.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HulksThunderclap
    .casting(&[CastingOption::Additional {
        cost: ManaCost::NONE,
        parts: &[CostPart::behold(&Filter::All(&[
            creature(),
            Filter::Subtype(Subtype::Gamma),
        ]))],
    }])
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::creature().distinct(),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ]))
            .if_paid(CastingKind::Additional),
        ])
        .effect(&sequence(&[
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            }),
            if_then(
                Condition::Paid(CastingKind::Additional),
                &destroy(nth_target(2)),
            ),
        ]))])
    .card();
