// Generated from the card store by `just card header`: notes go below the end marker.
//! Information Booth
//! Artifact — Attraction
//!
//! Visit — Draw a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InformationBooth
    .abilities(&[visit(&draw(you(), 1))])
    .card();
