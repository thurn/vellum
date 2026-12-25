// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichor Rats {1}{B}{B}
//! Creature — Phyrexian Rat, 2/1
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! When this creature enters, each player gets a poison counter.
// End of the generated card header.
// Provisional (unread ecba48329765, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IchorRats
    .keywords(Keywords::INFECT)
    .abilities(&[when_enters(&add_player_counters(
        each_player(),
        CounterKind::Poison,
        1,
    ))])
    .card();
