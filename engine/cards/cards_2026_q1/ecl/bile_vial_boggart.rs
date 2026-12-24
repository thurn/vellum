// Generated from the card store by `just card header`: notes go below the end marker.
//! Bile-Vial Boggart {B}
//! Creature — Goblin Assassin, 1/1
//!
//! When this creature dies, put a -1/-1 counter on up to one target creature.
// End of the generated card header.
// Provisional (unread ce773bae25d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BileVialBoggart
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&add_counters(target(), CounterKind::MinusOne, 1))])
    .card();
