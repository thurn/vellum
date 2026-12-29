// Generated from the card store by `just card header`: notes go below the end marker.
//! Studious First-Year {G}
//! Creature — Bear Wizard, 1/1
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Rampant Growth {1}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put that card onto the battlefield tapped, then
//! shuffle.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::StudiousFirstYearRampantGrowth,
    PrintedShape::StudiousFirstYear,
    &[
        Printed::StudiousFirstYear.abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::RampantGrowth
            .abilities(&[Ability::spell().effect(&search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ))])
            .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::StudiousFirstYearRampantGrowth;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Rampant Growth puts a basic land onto the battlefield tapped")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Forest; 3])
        .library(P0, &[Card::Mountain])
        .actions(&[
            ME.casts("Studious First-Year"),
            Resolve,
            ME.casts_face("Rampant Growth", FaceIx::BACK),
            Resolve,
            ME.picks_up_to(Card::Mountain),
            ME.tapped(Card::Mountain, 1),
        ])];
}
