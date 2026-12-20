// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruins Recluse {1}{G}
//! Creature — Spider, 1/1
//!
//! Reach, deathtouch
//! {3}{G}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 4d5bfeddc9c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinsRecluse
    .keywords(Keywords::DEATHTOUCH.union(Keywords::REACH))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{G}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
