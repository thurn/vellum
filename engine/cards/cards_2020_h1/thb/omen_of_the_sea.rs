// Generated from the card store by `just card header`: notes go below the end marker.
//! Omen of the Sea {1}{U}
//! Enchantment
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this enchantment enters, scry 2, then draw a card.
//! {2}{U}, Sacrifice this enchantment: Scry 2. (Look at the top two cards of your library, then put
//! any number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Phase draft ce0855c57076: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OmenOfTheSea
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&sequence(&[scry(you(), 2), draw(you(), 1)])),
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::SACRIFICE]))
            .effect(&scry(you(), 2)),
    ])
    .card();
