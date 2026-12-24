// Generated from the card store by `just card header`: notes go below the end marker.
//! Archers' Parapet {1}{G}
//! Creature — Wall, 0/5
//!
//! Defender
//! {1}{B}, {T}: Each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread 2256112d03bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchersParapet
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .effect(&lose_life(each_opponent(), 1)),
    ])
    .card();
