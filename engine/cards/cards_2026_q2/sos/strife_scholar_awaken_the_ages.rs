// Generated from the card store by `just card header`: notes go below the end marker.
//! Strife Scholar {2}{R}
//! Creature — Orc Sorcerer, 3/2
//!
//! Ward—Pay 2 life.
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Awaken the Ages {5}{R}
//! Sorcery
//!
//! Create two 2/2 red and white Spirit creature tokens.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TOKEN: CardDef = Token::SpiritTokenWr22.card();

pub static CARD: CardDef = card_with_shape(
    Card::StrifeScholarAwakenTheAges,
    PrintedShape::StrifeScholar,
    &[
        Printed::StrifeScholar.abilities(&[
            Ability::ward(Cost::of_parts(&[CostPart::Life(2)])),
            Ability::replacing(&Replacement::ENTERS_PREPARED),
        ]),
        Printed::AwakenTheAges.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &TOKEN,
            2,
        ))]),
    ],
)
.creating(&[&TOKEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::StrifeScholarAwakenTheAges;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Awaken the Ages creates two Spirits")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Mountain; 9])
        .actions(&[
            ME.casts("Strife Scholar"),
            Resolve,
            ME.casts_face("Awaken the Ages", FaceIx::BACK),
            Resolve,
            ME.controls("Spirit Token", 2),
        ])];
}
