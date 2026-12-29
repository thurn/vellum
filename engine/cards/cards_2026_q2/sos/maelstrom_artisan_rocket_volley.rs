// Generated from the card store by `just card header`: notes go below the end marker.
//! Maelstrom Artisan {1}{R}{R}
//! Creature — Minotaur Sorcerer, 3/2
//!
//! Haste
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Rocket Volley {1}{R}
//! Sorcery
//!
//! Destroy target nonbasic land.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MaelstromArtisanRocketVolley,
    PrintedShape::MaelstromArtisan,
    &[
        Printed::MaelstromArtisan
            .keywords(Keywords::HASTE)
            .abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::RocketVolley.abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, nonbasic_land()))
            .effect(&destroy(target()))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::MaelstromArtisanRocketVolley;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Rocket Volley destroys a nonbasic land")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Mountain; 5])
        .battlefield(P1, &[Prop::NonbasicLand])
        .actions(&[
            ME.casts("Maelstrom Artisan"),
            Resolve,
            ME.casts_face("Rocket Volley", FaceIx::BACK),
            Resolve,
            THEM.has(Zone::Graveyard, Prop::NonbasicLand, 1),
        ])];
}
