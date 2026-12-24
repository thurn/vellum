// Generated from the card store by `just card header`: notes go below the end marker.
//! Archers' Parapet {1}{G}
//! Creature — Wall, 0/5
//!
//! Defender
//! {1}{B}, {T}: Each opponent loses 1 life.
// End of the generated card header.
// Phase draft 2256112d03bc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchersParapet
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .effect(&lose_life(each_opponent(), 1)),
    ])
    .card();
