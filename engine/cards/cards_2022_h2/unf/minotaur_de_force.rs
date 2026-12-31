// Generated from the card store by `just card header`: notes go below the end marker.
//! Minotaur de Force {1}{R}
//! Creature — Minotaur Performer, 2/1
//!
//! Haste
//! When this creature enters, you get {TK}, then you may put a sticker on a nonland permanent you
//! own.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinotaurDeForce
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&sequence(&[
        add_player_counters(you(), CounterKind::Ticket, 1),
        may_put_sticker(nonland_permanent_you_own()),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
