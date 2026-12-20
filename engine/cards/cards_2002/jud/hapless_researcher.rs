// Generated from the card store by `just card header`: notes go below the end marker.
//! Hapless Researcher {U}
//! Creature — Human Wizard, 1/1
//!
//! Sacrifice this creature: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft aa8ff902a9d0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaplessResearcher
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
