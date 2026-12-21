// Generated from the card store by `just card header`: notes go below the end marker.
//! Silvergill Peddler {2}{U}
//! Creature — Merfolk Citizen, 2/3
//!
//! Whenever this creature becomes tapped, draw a card, then discard a card.
// End of the generated card header.
// Phase draft ac366dc935c4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilvergillPeddler
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
