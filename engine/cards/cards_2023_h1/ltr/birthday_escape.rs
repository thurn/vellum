// Generated from the card store by `just card header`: notes go below the end marker.
//! Birthday Escape {U}
//! Sorcery
//!
//! Draw a card. The Ring tempts you.
// End of the generated card header.
// Phase draft 3aa135cceb42: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
