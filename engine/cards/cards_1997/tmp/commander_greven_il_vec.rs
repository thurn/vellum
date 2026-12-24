// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander Greven il-Vec {3}{B}{B}{B}
//! Legendary Creature — Phyrexian Human Warrior, 7/5
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! When Commander Greven il-Vec enters, sacrifice a creature.
// End of the generated card header.
// Provisional (unread 15e3bbeeef20, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommanderGrevenIlVec
    .keywords(Keywords::FEAR)
    .abilities(&[when_enters(&sacrifice_chosen(
        you(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
