// Generated from the card store by `just card header`: notes go below the end marker.
//! Strix Lookout {1}{U}
//! Creature — Bird, 1/2
//!
//! Flying, vigilance (Attacking doesn't cause this creature to tap.)
//! {1}{U}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 9c635c616455, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrixLookout
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
