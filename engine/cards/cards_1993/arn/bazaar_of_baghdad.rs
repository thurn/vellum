// Generated from the card store by `just card header`: notes go below the end marker.
//! Bazaar of Baghdad
//! Land
//!
//! {T}: Draw two cards, then discard three cards.
// End of the generated card header.
// Phase draft 8aac661a6317: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BazaarOfBaghdad
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 2), discard(you(), 3)]))
    ])
    .card();
