// Generated from the card store by `just card header`: notes go below the end marker.
//! Reiterating Bolt {1}{R}
//! Sorcery
//!
//! Replicate—Pay {E}{E}{E}. (When you cast this spell, copy it for each time you paid its replicate
//! cost. You may choose new targets for the copies.)
//! Reiterating Bolt deals 3 damage to target creature or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReiteratingBolt
    .casting(&[CastingOption::Replicate {
        cost: ManaCost::NONE,
        parts: &[CostPart::PayCounters(CounterKind::Energy, 3)],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
    ])
    .card();
