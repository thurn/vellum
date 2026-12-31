// Generated from the card store by `just card header`: notes go below the end marker.
//! Stiltstrider {3}{G}{G}
//! Creature — Rhino Performer, 5/4
//!
//! Reach
//! When Stiltstrider enters, you get {TK}{TK}, then you may put a sticker on a nonland permanent
//! you own.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stiltstrider
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&sequence(&[
        add_player_counters(you(), CounterKind::Ticket, 2),
        may_put_sticker(nonland_permanent_you_own()),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
