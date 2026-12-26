// Generated from the card store by `just card header`: notes go below the end marker.
//! Sibilant Spirit {5}{U}
//! Creature — Spirit, 5/6
//!
//! Flying
//! Whenever this creature attacks, defending player may draw a card.
// End of the generated card header.
// Provisional (unread d7d38fd364b3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SibilantSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&may(
        defending_player(),
        &draw(defending_player(), 1),
    ))])
    .card();
