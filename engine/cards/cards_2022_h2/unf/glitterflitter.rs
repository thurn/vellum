// Generated from the card store by `just card header`: notes go below the end marker.
//! Glitterflitter {2}{U}
//! Creature — Faerie Performer, 2/2
//!
//! Flying
//! When Glitterflitter enters, you get {TK}, then you may put a sticker on a nonland permanent you
//! own.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Glitterflitter
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        add_player_counters(you(), CounterKind::Ticket, 1),
        may_put_sticker(nonland_permanent_you_own()),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
