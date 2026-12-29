// Generated from the card store by `just card header`: notes go below the end marker.
//! Honorbound Page {3}{W}
//! Creature — Cat Cleric, 3/3
//!
//! First strike
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Forum's Favor {W}
//! Sorcery
//!
//! Target creature gets +1/+0 and gains flying until end of turn.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HonorboundPageForumsFavor,
    PrintedShape::HonorboundPage,
    &[
        Printed::HonorboundPage
            .keywords(Keywords::FIRST_STRIKE)
            .abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::ForumsFavor.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ),
        )]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::HonorboundPageForumsFavor;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Forum's Favor gives +1/+0 until end of turn")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Plains; 5])
        .actions(&[
            ME.casts("Honorbound Page"),
            Resolve,
            ME.casts_face("Forum's Favor", FaceIx::BACK),
            Resolve,
            ME.pt("Honorbound Page", 4, 3),
            advance_to(2, TurnStep::PrecombatMain),
            ME.pt("Honorbound Page", 3, 3),
        ])];
}
