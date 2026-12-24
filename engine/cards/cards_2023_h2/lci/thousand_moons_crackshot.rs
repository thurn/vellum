// Generated from the card store by `just card header`: notes go below the end marker.
//! Thousand Moons Crackshot {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! Whenever this creature attacks, you may pay {2}{W}. When you do, tap target creature.
// End of the generated card header.
// Provisional (unread 81f8bb08fa70, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThousandMoonsCrackshot
    .abilities(&[
        whenever_attacks(&sequence(&[
            may_pay(you(), mana("{2}{W}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
