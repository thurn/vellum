// Generated from the card store by `just card header`: notes go below the end marker.
//! Hypnotic Sprite {U}{U}
//! Creature — Faerie, 2/1
//!
//! Flying
//!
//! Mesmeric Glare {2}{U}
//! Instant — Adventure
//!
//! Counter target spell with mana value 3 or less. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Phase draft fc078d3ed371: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HypnoticSprite,
    PrintedShape::HypnoticSprite,
    &[
        Printed::HypnoticSprite.keywords(Keywords::FLYING),
        Printed::MesmericGlare.abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, mana_value_at_most(3)))
            .effect(&counter(target()))]),
    ],
);
