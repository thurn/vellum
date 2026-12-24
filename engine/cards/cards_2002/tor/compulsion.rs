// Generated from the card store by `just card header`: notes go below the end marker.
//! Compulsion {1}{U}
//! Enchantment
//!
//! {1}{U}, Discard a card: Draw a card.
//! {1}{U}, Sacrifice this enchantment: Draw a card.
// End of the generated card header.
// Provisional (unread 9f5c239b94d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Compulsion
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::discard(Filter::Any)]))
            .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
