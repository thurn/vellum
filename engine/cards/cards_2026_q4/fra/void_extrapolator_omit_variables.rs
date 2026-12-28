// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Extrapolator {1}{B}
//! Creature — Aetherborn Warlock, 2/2
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//! Threshold — This creature gets +1/+1 as long as there are seven or more cards in your graveyard.
//!
//! Omit Variables {U/B}
//! Sorcery
//!
//! Mill three cards. (Put the top three cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VoidExtrapolatorOmitVariables,
    PrintedShape::VoidExtrapolator,
    &[
        Printed::VoidExtrapolator
            .abilities(&[
                Ability::replacing(&Replacement::ENTERS_PREPARED),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: Some(Condition::Compare(
                        Amount::Count(&graveyard_of(&Players::You)),
                        Comparison::AtLeast,
                        Amount::Fixed(7),
                    )),
                    modifications: &[Modification::ModifyPt(1, 1)],
                }),
            ])
            .flavor_words(&[FlavorWord::new(1, "Threshold")]),
        Printed::OmitVariables.abilities(&[Ability::spell().effect(&mill(you(), 3))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::VoidExtrapolatorOmitVariables;
    const VOID: &str = "Void Extrapolator";
    const OMIT: &str = "Omit Variables";
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Omit Variables reaches threshold, and its copy adds no card")
        .hand(P0, &[SELF])
        .battlefield(P0, &[SWAMP; 3])
        .graveyard(P0, &[SWAMP; 4])
        .library(P0, &[SWAMP; 5])
        .actions(&[
            ME.casts(VOID),
            Resolve,
            ME.pt(VOID, 2, 2),
            ME.casts_face(OMIT, FaceIx::BACK),
            Resolve,
            ME.has_cards(Zone::Graveyard, 7),
            ME.pt(VOID, 3, 3),
        ])];
}
