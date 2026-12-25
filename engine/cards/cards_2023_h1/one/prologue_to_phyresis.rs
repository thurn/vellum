// Generated from the card store by `just card header`: notes go below the end marker.
//! Prologue to Phyresis {1}{U}
//! Instant
//!
//! Each opponent gets a poison counter.
//! Draw a card.
// End of the generated card header.
// Provisional (unread e220b093067d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrologueToPhyresis
    .abilities(&[Ability::spell().effect(&sequence(&[
        add_player_counters(each_opponent(), CounterKind::Poison, 1),
        draw(you(), 1),
    ]))])
    .card();
