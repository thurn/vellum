// Generated from the card store by `just card header`: notes go below the end marker.
//! Wretched Throng {1}{U}
//! Creature — Zombie Horror, 2/1
//!
//! When this creature dies, you may search your library for a card named Wretched Throng, reveal
//! it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread b3bb606aa9d5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WretchedThrong
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(
        you(),
        &search(you(), Filter::Named("Wretched Throng"), Found::RevealToHand),
    ))])
    .card();
