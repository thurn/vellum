// Generated from the card store by `just card header`: notes go below the end marker.
//! Greed {3}{B}
//! Enchantment
//!
//! {B}, Pay 2 life: Draw a card.
// End of the generated card header.
// Provisional (unread cf6cd6bf88f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Greed
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::Life(2)])).effect(&draw(you(), 1)),
    ])
    .card();
