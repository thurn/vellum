// Generated from the card store by `just card header`: notes go below the end marker.
//! Dong Zhou, the Tyrant {4}{R}
//! Legendary Creature — Human Soldier, 3/3
//!
//! When Dong Zhou enters, target creature an opponent controls deals damage equal to its power to
//! that player.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DongZhouTheTyrant
    .abilities(&[
        when_enters(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: target(),
            to: &Recipients::Players(controller_of(target())),
            amount: Amount::Power(target()),
        }))
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))),
    ])
    .card();
