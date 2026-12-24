// Generated from the card store by `just card header`: notes go below the end marker.
//! Adder-Staff Boggart {1}{R}
//! Creature — Goblin Warrior, 2/1
//!
//! When this creature enters, clash with an opponent. If you win, put a +1/+1 counter on this
//! creature. (Each clashing player reveals the top card of their library, then puts that card on
//! their choice of the top or bottom. A player wins if their card had a greater mana value.)
// End of the generated card header.
// Phase draft 3824bb0f96b2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdderStaffBoggart
    .abilities(&[when_enters(&sequence(&[
        clash_with_an_opponent(),
        if_then(
            if_you_win_the_clash(),
            &add_counters(this(), CounterKind::PlusOne, 1),
        ),
    ]))])
    .card();
