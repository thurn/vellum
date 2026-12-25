// Generated from the card store by `just card header`: notes go below the end marker.
//! Foulmire Knight {B}
//! Creature — Zombie Knight, 1/1
//!
//! Deathtouch
//!
//! Profane Insight {2}{B}
//! Instant — Adventure
//!
//! You draw a card and you lose 1 life. (Then exile this card. You may cast the creature later from
//! exile.)
// End of the generated card header.
// Provisional (unread f29a90ef2be8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FoulmireKnight,
    PrintedShape::FoulmireKnight,
    &[
        Printed::FoulmireKnight.keywords(Keywords::DEATHTOUCH),
        Printed::ProfaneInsight.abilities(&[Ability::spell()
            .says_you()
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))]),
    ],
);
