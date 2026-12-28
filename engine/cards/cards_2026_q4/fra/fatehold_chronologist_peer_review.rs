// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatehold Chronologist {1}{W/U}
//! Creature — Bird Wizard, 1/2
//!
//! Flying
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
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
    Card::FateholdChronologistPeerReview,
    PrintedShape::FateholdChronologist,
    &[
        Printed::FateholdChronologist
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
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

    const SELF: &str = Card::FateholdChronologistPeerReview;
    const BIRD: &str = "Fatehold Chronologist";
    const REVIEW: &str = "Peer Review";
    const ISLAND: &str = Card::Island;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Peer Review makes a Cadet, and its surveil may bin the top card")
        .hand(P0, &[SELF])
        .battlefield(P0, &[ISLAND; 5])
        .library(P0, &[FOREST, ISLAND])
        .actions(&[
            ME.casts(BIRD),
            Resolve,
            ME.casts_face(REVIEW, FaceIx::BACK),
            Resolve,
            ME.picks_up_to(FOREST),
            ME.has(Zone::Graveyard, FOREST, 1),
            ME.controls("Cadet", 1),
        ])];
}
