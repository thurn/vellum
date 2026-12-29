// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellbook Seeker {3}{U}
//! Creature — Bird Wizard, 3/3
//!
//! Flying
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Careful Study {U}
//! Sorcery
//!
//! Draw two cards, then discard two cards.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SpellbookSeekerCarefulStudy,
    PrintedShape::SpellbookSeeker,
    &[
        Printed::SpellbookSeeker
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::CarefulStudy
            .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 2), discard(you(), 2)]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::SpellbookSeekerCarefulStudy;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Careful Study draws two and discards two")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Island; 5])
        .library(P0, &[Card::Plains, Card::Plains])
        .actions(&[
            ME.casts("Spellbook Seeker"),
            Resolve,
            ME.casts_face("Careful Study", FaceIx::BACK),
            Resolve,
            ME.has(Zone::Hand, Card::Plains, 0),
            ME.has(Zone::Graveyard, Card::Plains, 2),
        ])];
}
