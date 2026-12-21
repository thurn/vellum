// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander Greven il-Vec {3}{B}{B}{B}
//! Legendary Creature — Phyrexian Human Warrior, 7/5
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! When Commander Greven il-Vec enters, sacrifice a creature.
// End of the generated card header.
// Phase draft 15e3bbeeef20: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommanderGrevenIlVec
    .keywords(Keywords::FEAR)
    .abilities(&[when_enters(&sacrifice_chosen(
        you(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
