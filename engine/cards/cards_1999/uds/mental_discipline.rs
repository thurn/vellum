// Generated from the card store by `just card header`: notes go below the end marker.
//! Mental Discipline {1}{U}{U}
//! Enchantment
//!
//! {1}{U}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (unread c9b8e545a114, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MentalDiscipline
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::discard(Filter::Any)]))
            .effect(&draw(you(), 1)),
    ])
    .card();
