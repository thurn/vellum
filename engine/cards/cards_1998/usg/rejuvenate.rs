// Generated from the card store by `just card header`: notes go below the end marker.
//! Rejuvenate {3}{G}
//! Sorcery
//!
//! You gain 6 life.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft eb09660298ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rejuvenate
    .abilities(&[
        Ability::spell().effect(&gain_life(you(), 6)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
