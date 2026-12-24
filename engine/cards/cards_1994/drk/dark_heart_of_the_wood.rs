// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Heart of the Wood {B}{G}
//! Enchantment
//!
//! Sacrifice a Forest: You gain 3 life.
// End of the generated card header.
// Provisional (unread 0f9c4197e513, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkHeartOfTheWood
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Forest,
        ))]))
        .effect(&gain_life(you(), 3)),
    ])
    .card();
