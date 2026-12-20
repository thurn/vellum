// Generated from the card store by `just card header`: notes go below the end marker.
//! Unfulfilled Desires {1}{U}{B}
//! Enchantment
//!
//! {1}, Pay 1 life: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft b86db174bc5c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnfulfilledDesires
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::Life(1)]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
