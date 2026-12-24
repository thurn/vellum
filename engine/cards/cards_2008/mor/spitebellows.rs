// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitebellows {5}{R}
//! Creature — Elemental, 6/1
//!
//! When this creature leaves the battlefield, it deals 6 damage to target creature.
//! Evoke {1}{R}{R} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 18790b2463d4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Spitebellows
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            }),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{1}{R}{R}"),
        parts: &[],
    }])
    .card();
