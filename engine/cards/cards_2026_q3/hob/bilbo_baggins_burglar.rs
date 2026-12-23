// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilbo Baggins, Burglar {2}{U}
//! Legendary Creature — Halfling Rogue, 2/1
//!
//! When Bilbo Baggins enters, draw a card.
//!
//! Take a Glance {U}
//! Sorcery — Adventure
//!
//! Scry 2. (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Phase draft a9b8a69fb7c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BilboBagginsBurglar,
    PrintedShape::BilboBagginsBurglar,
    &[
        Printed::BilboBagginsBurglar.abilities(&[when_enters(&draw(you(), 1))]),
        Printed::TakeAGlance.abilities(&[Ability::spell().effect(&scry(you(), 2))]),
    ],
);
