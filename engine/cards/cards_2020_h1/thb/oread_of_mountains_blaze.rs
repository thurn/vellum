// Generated from the card store by `just card header`: notes go below the end marker.
//! Oread of Mountain's Blaze {1}{R}
//! Enchantment Creature — Nymph, 1/3
//!
//! {2}{R}, Discard a card: Draw a card.
// End of the generated card header.
// Phase draft d30e35daa3e8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OreadOfMountainsBlaze
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::discard(Filter::Any)]))
            .effect(&draw(you(), 1)),
    ])
    .card();
