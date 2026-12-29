// Generated from the card store by `just card header`: notes go below the end marker.
//! Quill-Blade Laureate {1}{W}
//! Creature — Human Cleric, 1/1
//!
//! Double strike
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Twofold Intent {1}{W}
//! Sorcery
//!
//! Target creature gets +1/+0 and gains double strike until end of turn.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::QuillBladeLaureateTwofoldIntent,
    PrintedShape::QuillBladeLaureate,
    &[
        Printed::QuillBladeLaureate
            .keywords(Keywords::DOUBLE_STRIKE)
            .abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::TwofoldIntent.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
                ],
                Duration::EndOfTurn,
            ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::QuillBladeLaureateTwofoldIntent;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Twofold Intent gives +1/+0 until end of turn")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Plains; 4])
        .actions(&[
            ME.casts("Quill-Blade Laureate"),
            Resolve,
            ME.casts_face("Twofold Intent", FaceIx::BACK),
            Resolve,
            ME.pt("Quill-Blade Laureate", 2, 1),
        ])];
}
