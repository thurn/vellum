// Generated from the card store by `just card header`: notes go below the end marker.
//! Infectious Inquiry {2}{B}
//! Sorcery
//!
//! You draw two cards and you lose 2 life. Each opponent gets a poison counter.
// End of the generated card header.
// Provisional (unread 231ff5e7240e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfectiousInquiry
    .abilities(&[Ability::spell()
        .says_you()
        .joined(&[vellum_card::Join::And])
        .effect(&sequence(&[
            draw(you(), 2),
            lose_life(you(), 2),
            add_player_counters(each_opponent(), CounterKind::Poison, 1),
        ]))])
    .card();
