// Generated from the card store by `just card header`: notes go below the end marker.
//! Advocate of the Beast {2}{G}
//! Creature — Elf Shaman, 2/3
//!
//! At the beginning of your end step, put a +1/+1 counter on target Beast creature you control.
// End of the generated card header.
// Phase draft 78a3ce201025: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
