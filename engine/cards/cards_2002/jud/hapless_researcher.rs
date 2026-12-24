// Generated from the card store by `just card header`: notes go below the end marker.
//! Hapless Researcher {U}
//! Creature — Human Wizard, 1/1
//!
//! Sacrifice this creature: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread aa8ff902a9d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaplessResearcher
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
