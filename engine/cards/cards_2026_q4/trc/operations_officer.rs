// Generated from the card store by `just card header`: notes go below the end marker.
//! Operations Officer {3}{W}
//! Creature — Human Officer, 2/2
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! When this creature enters, draw a card.
//! Whenever this creature attacks, put a +1/+1 counter on it.
// End of the generated card header.
// Phase draft 5e33b4724a21: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OperationsOfficer
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        when_enters(&draw(you(), 1)),
        whenever_attacks(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
