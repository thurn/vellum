// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Hippo {4}{G}{G}
//! Creature — Hippo, 5/6
//!
//! Trample
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 23b226af2009: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampagingHippo
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
