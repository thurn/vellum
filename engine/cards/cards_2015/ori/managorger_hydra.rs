// Generated from the card store by `just card header`: notes go below the end marker.
//! Managorger Hydra {2}{G}
//! Creature — Hydra, 1/1
//!
//! Trample
//! Whenever a player casts a spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft a771db0b059b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManagorgerHydra
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
