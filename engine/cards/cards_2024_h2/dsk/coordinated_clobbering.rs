// Generated from the card store by `just card header`: notes go below the end marker.
//! Coordinated Clobbering {G}
//! Sorcery
//!
//! Tap one or two target untapped creatures you control. They each deal damage equal to their power
//! to target creature an opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoordinatedClobbering
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[creature(), untapped(), yours()])).range(1, 2),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ])
        .effect(&sequence(&[
            Effect::Tap(target()),
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            }),
        ]))])
    .card();
