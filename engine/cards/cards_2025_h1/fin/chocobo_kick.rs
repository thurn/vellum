// Generated from the card store by `just card header`: notes go below the end marker.
//! Chocobo Kick {1}{G}
//! Sorcery
//!
//! Kicker—Return a land you control to its owner's hand. (You may return a land you control to its
//! owner's hand in addition to any other costs as you cast this spell.)
//! Target creature you control deals damage equal to its power to target creature an opponent
//! controls. If this spell was kicked, the creature you control deals twice that much damage
//! instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONCE: Effect = Effect::Damage(DamageInstruction::DealDamageFrom {
    from: target(),
    to: &Recipients::Permanents(nth_target(1)),
    amount: Amount::Power(target()),
});

static TWICE: Effect = Effect::Damage(DamageInstruction::DealDamageFrom {
    from: target(),
    to: &Recipients::Permanents(nth_target(1)),
    amount: Amount::Times(2, &Amount::Power(target())),
});

pub static CARD: CardDef = Printed::ChocoboKick
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts: &[CostPart::return_to_hand(land())],
    }])
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &TWICE,
            &ONCE,
        ))])
    .card();
