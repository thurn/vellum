// Generated from the card store by `just card header`: notes go below the end marker.
//! Jubilant Mascot {2}{W}
//! Creature — Homunculus, 1/1
//!
//! At the beginning of combat on your turn, you may pay {3}{W}. If you do, support 2. (Put a +1/+1
//! counter on each of up to two other target creatures.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JubilantMascot
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&sequence(&[
                may_pay(you(), mana("{3}{W}")),
                if_then(
                    if_you_do(),
                    &add_counters(target(), CounterKind::PlusOne, 1),
                ),
            ])),
    ])
    .card();
