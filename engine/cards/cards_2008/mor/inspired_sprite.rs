// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspired Sprite {3}{U}
//! Creature — Faerie Wizard, 2/2
//!
//! Flash
//! Flying
//! Whenever you cast a Wizard spell, you may untap this creature.
//! {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 20f41867de46, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiredSprite
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Wizard),
        ))
        .effect(&may(you(), &Effect::Untap(this()))),
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
