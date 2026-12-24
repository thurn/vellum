// Generated from the card store by `just card header`: notes go below the end marker.
//! Unfulfilled Desires {1}{U}{B}
//! Enchantment
//!
//! {1}, Pay 1 life: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread b86db174bc5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnfulfilledDesires
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::Life(1)]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
