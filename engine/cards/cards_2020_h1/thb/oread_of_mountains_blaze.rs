// Generated from the card store by `just card header`: notes go below the end marker.
//! Oread of Mountain's Blaze {1}{R}
//! Enchantment Creature — Nymph, 1/3
//!
//! {2}{R}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (unread d30e35daa3e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OreadOfMountainsBlaze
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::discard(Filter::Any)]))
            .effect(&draw(you(), 1)),
    ])
    .card();
