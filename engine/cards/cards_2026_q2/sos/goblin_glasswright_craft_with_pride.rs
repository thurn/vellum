// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Glasswright {1}{R}
//! Creature — Goblin Sorcerer, 2/2
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Craft with Pride {R}
//! Sorcery
//!
//! Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any
//! color.")
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = card_with_shape(
    Card::GoblinGlasswrightCraftWithPride,
    PrintedShape::GoblinGlasswright,
    &[
        Printed::GoblinGlasswright.abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::CraftWithPride.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &TREASURE,
            1,
        ))]),
    ],
)
.creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::GoblinGlasswrightCraftWithPride;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Craft with Pride creates one Treasure")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Mountain; 3])
        .actions(&[
            ME.casts("Goblin Glasswright"),
            Resolve,
            ME.casts_face("Craft with Pride", FaceIx::BACK),
            Resolve,
            ME.controls("Treasure Token", 1),
        ])];
}
