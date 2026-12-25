// Generated from the card store by `just card header`: notes go below the end marker.
//! Infectious Inquiry {2}{B}
//! Sorcery
//!
//! You draw two cards and you lose 2 life. Each opponent gets a poison counter.
// End of the generated card header.
// Provisional (unread 9ec03590f9e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfectiousInquiry
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        lose_life(you(), 2),
        add_player_counters(each_opponent(), CounterKind::Poison, 1),
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
