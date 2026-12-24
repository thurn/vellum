// Generated from the card store by `just card header`: notes go below the end marker.
//! Advocate of the Beast {2}{G}
//! Creature — Elf Shaman, 2/3
//!
//! At the beginning of your end step, put a +1/+1 counter on target Beast creature you control.
// End of the generated card header.
// Provisional (unread 78a3ce201025, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdvocateOfTheBeast
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Beast),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
