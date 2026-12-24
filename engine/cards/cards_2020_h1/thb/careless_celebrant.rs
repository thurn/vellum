// Generated from the card store by `just card header`: notes go below the end marker.
//! Careless Celebrant {1}{R}
//! Creature — Satyr Shaman, 2/1
//!
//! When this creature dies, it deals 2 damage to target creature or planeswalker an opponent
//! controls.
// End of the generated card header.
// Provisional (unread 3d8db7a20f5a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarelessCelebrant
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();
