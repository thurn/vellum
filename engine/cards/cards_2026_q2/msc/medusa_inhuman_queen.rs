// Generated from the card store by `just card header`: notes go below the end marker.
//! Medusa, Inhuman Queen {2}{G}
//! Legendary Creature — Inhuman Noble Hero, 2/2
//!
//! Reach, vigilance
//! Whenever a player casts a noncreature spell, put a +1/+1 counter on Medusa.
// End of the generated card header.
// Phase draft 69652d3b79bb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::MedusaInhumanQueen
        .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
        .abilities(&[
            Ability::triggered(&Trigger::casts(each_player(), noncreature()))
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
