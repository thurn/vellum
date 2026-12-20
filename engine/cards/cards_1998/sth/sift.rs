// Generated from the card store by `just card header`: notes go below the end marker.
//! Sift {3}{U}
//! Sorcery
//!
//! Draw three cards, then discard a card.
// End of the generated card header.
// Phase draft a8ac7f1b412b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sift
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 3), discard(you(), 1)]))])
    .card();
