// Generated from the card store by `just card header`: notes go below the end marker.
//! Birthday Escape {U}
//! Sorcery
//!
//! Draw a card. The Ring tempts you.
// End of the generated card header.
// Provisional (unread 3aa135cceb42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BirthdayEscape
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 1), ring_tempts(you())]))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
