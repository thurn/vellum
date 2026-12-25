// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrieking Specter {5}{B}
//! Creature — Specter, 2/2
//!
//! Flying
//! Whenever this creature attacks, defending player discards a card.
// End of the generated card header.
// Provisional (unread 30a0793e83a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShriekingSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&discard(defending_player(), 1))])
    .card();
