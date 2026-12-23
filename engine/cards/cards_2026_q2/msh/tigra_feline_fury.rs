// Generated from the card store by `just card header`: notes go below the end marker.
//! Tigra, Feline Fury {1}{G}
//! Legendary Creature — Cat Human Hero, 2/1
//!
//! Flash
//! Trample
//! Whenever you gain life, put a +1/+1 counter on Tigra.
// End of the generated card header.
// Phase draft c72b5083aef8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TigraFelineFury
    .keywords(Keywords::FLASH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
