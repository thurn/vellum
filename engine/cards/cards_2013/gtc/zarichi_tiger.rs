// Generated from the card store by `just card header`: notes go below the end marker.
//! Zarichi Tiger {3}{W}
//! Creature — Cat, 2/3
//!
//! {1}{W}, {T}: You gain 2 life.
// End of the generated card header.
// Phase draft c16a984b59f0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZarichiTiger
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP])).effect(&gain_life(you(), 2)),
    ])
    .card();
