// Generated from the card store by `just card header`: notes go below the end marker.
//! Landscape Painter {1}{U}
//! Creature — Merfolk Wizard, 2/1
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Vibrant Idea {4}{U}
//! Sorcery
//!
//! Draw two cards.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LandscapePainterVibrantIdea,
    PrintedShape::LandscapePainter,
    &[
        Printed::LandscapePainter.abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::VibrantIdea.abilities(&[Ability::spell().effect(&draw(you(), 2))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::LandscapePainterVibrantIdea;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Vibrant Idea draws two cards")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Island; 7])
        .library(P0, &[Card::Island, Card::Island])
        .actions(&[
            ME.casts("Landscape Painter"),
            Resolve,
            ME.casts_face("Vibrant Idea", FaceIx::BACK),
            Resolve,
            ME.has(Zone::Hand, Card::Island, 2),
        ])];
}
