// Generated from the card store by `just card header`: notes go below the end marker.
//! Screaming Phantom {2}{B}
//! Creature — Spirit, 2/2
//!
//! Flying
//! Whenever this creature attacks, mill a card. (Put the top card of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (unread 422b403b9599, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreamingPhantom
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&mill(you(), 1))])
    .card();
