// Generated from the card store by `just card header`: notes go below the end marker.
//! Young Blue Dragon {4}{U}
//! Creature — Dragon, 3/3
//!
//! Flying
//!
//! Sand Augury {1}{U}
//! Sorcery — Adventure
//!
//! Scry 1, then draw a card. (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Phase draft 58fcfed58d32: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::YoungBlueDragon,
    PrintedShape::YoungBlueDragon,
    &[
        Printed::YoungBlueDragon.keywords(Keywords::FLYING),
        Printed::SandAugury
            .abilities(&[Ability::spell().effect(&sequence(&[scry(you(), 1), draw(you(), 1)]))]),
    ],
);
