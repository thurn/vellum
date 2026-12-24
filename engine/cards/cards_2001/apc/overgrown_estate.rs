// Generated from the card store by `just card header`: notes go below the end marker.
//! Overgrown Estate {W}{B}{G}
//! Enchantment
//!
//! Sacrifice a land: You gain 3 life.
// End of the generated card header.
// Provisional (unread e3891ab3d113, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OvergrownEstate
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .effect(&gain_life(you(), 3)),
    ])
    .card();
