// Generated from the card store by `just card header`: notes go below the end marker.
//! Torch Slinger {2}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! Kicker {1}{R} (You may pay an additional {1}{R} as you cast this spell.)
//! When this creature enters, if it was kicked, it deals 2 damage to target creature.
// End of the generated card header.
// Provisional (unread 18852f4c9a3d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TorchSlinger
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
