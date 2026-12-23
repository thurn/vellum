// Generated from the card store by `just card header`: notes go below the end marker.
//! Expanding Ooze {1}{B}{G}
//! Creature — Ooze, 3/3
//!
//! {B}{G}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
//! Whenever this creature attacks, put a +1/+1 counter on target modified creature you control.
//! (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Phase draft b018b79bc1da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExpandingOoze
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}{G}"))).effect(&Effect::Adapt(1)),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Modified,
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
