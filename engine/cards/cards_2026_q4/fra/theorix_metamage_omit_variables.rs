// Generated from the card store by `just card header`: notes go below the end marker.
//! Theorix Metamage {2}{U/B}
//! Creature — Shade Wizard, 2/3
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//! Threshold — This creature gets +1/+0 and has flying as long as there are seven or more cards in
//! your graveyard.
//!
//! Omit Variables {U/B}
//! Sorcery
//!
//! Mill three cards. (Put the top three cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = card_with_shape(
    Card::TheorixMetamageOmitVariables,
    PrintedShape::TheorixMetamage,
    &[
        Printed::TheorixMetamage
            .abilities(&[
                Ability::replacing(&Replacement::ENTERS_PREPARED),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: Some(THRESHOLD),
                    modifications: &[
                        Modification::ModifyPt(1, 0),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                }),
            ])
            .flavor_words(&[FlavorWord::new(1, "Threshold")]),
        Printed::OmitVariables.abilities(&[Ability::spell().effect(&mill(you(), 3))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::TheorixMetamageOmitVariables;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Omit Variables reaches threshold for Theorix Metamage")
                .hand(P0, &[CARD_NAME])
                .battlefield(P0, &[Card::Island; 4])
                .graveyard(P0, &[Card::Island; 4])
                .library(P0, &[Card::Island; 4])
                .actions(&[
                    ME.casts("Theorix Metamage"),
                    Resolve,
                    ME.pt("Theorix Metamage", 2, 3),
                    ME.casts_face("Omit Variables", FaceIx::BACK),
                    Resolve,
                    ME.has(Zone::Graveyard, Card::Island, 7),
                    ME.pt("Theorix Metamage", 3, 3),
                ]),
        ];
}
