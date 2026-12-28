// Generated from the card store by `just card header`: notes go below the end marker.
//! Semester Foreseer {3}{U}
//! Creature — Human Wizard, 3/4
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//! When this creature enters, surveil 1.
//!
//! Peer Review {2}{W/U}
//! Sorcery
//!
//! Create a 2/2 colorless Wizard Soldier creature token named Cadet. Surveil 1.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CADET: CardDef = Token::Cadet.card();

pub static CARD: CardDef = card_with_shape(
    Card::SemesterForeseerPeerReview,
    PrintedShape::SemesterForeseer,
    &[
        Printed::SemesterForeseer.abilities(&[
            Ability::replacing(&Replacement::ENTERS_PREPARED),
            when_enters(&surveil(you(), 1)),
        ]),
        Printed::PeerReview.abilities(&[Ability::spell().effect(&sequence(&[
            create_tokens(you(), &CADET, 1),
            surveil(you(), 1),
        ]))]),
    ],
)
.creating(&[&CADET]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::SemesterForeseerPeerReview;
    const SEER: &str = "Semester Foreseer";
    const REVIEW: &str = "Peer Review";
    const ISLAND: &str = Card::Island;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Semester Foreseer surveils as it enters and again with Peer Review")
        .hand(P0, &[SELF])
        .battlefield(P0, &[ISLAND; 7])
        .library(P0, &[FOREST, FOREST, ISLAND])
        .actions(&[
            ME.casts(SEER),
            Resolve,
            ME.has(Zone::Exile, REVIEW, 1),
            Resolve,
            ME.picks_up_to(FOREST),
            ME.has(Zone::Graveyard, FOREST, 1),
            ME.casts_face(REVIEW, FaceIx::BACK),
            Resolve,
            ME.picks_up_to(FOREST),
            ME.has(Zone::Graveyard, FOREST, 2),
            ME.controls("Cadet", 1),
        ])];
}
