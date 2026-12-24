// Generated from the card store by `just card header`: notes go below the end marker.
//! Silvergill Peddler {2}{U}
//! Creature — Merfolk Citizen, 2/3
//!
//! Whenever this creature becomes tapped, draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread ac366dc935c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilvergillPeddler
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
