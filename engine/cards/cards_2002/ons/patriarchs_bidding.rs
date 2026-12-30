// Generated from the card store by `just card header`: notes go below the end marker.
//! Patriarch's Bidding {3}{B}{B}
//! Sorcery
//!
//! Each player chooses a creature type. Each player returns all creature cards of a type chosen
//! this way from their graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatriarchsBidding
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::EachPlayerChoosesCreatureType { among: creature() }),
        Effect::OwnersPut(&return_to_battlefield(those())),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BIDDING: &str = Card::PatriarchsBidding;

    pub const SCENARIOS: &[Scenario] = &[
        // A changeling has every creature type (see CR 702.73a), the types no card names
        // among them.
        Scenario::new("Patriarch's Bidding for another creature type returns a changeling")
            .interaction(&[Card::FeistySpikeling])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[BIDDING])
            .graveyard(P0, &[Card::FeistySpikeling, Prop::Vanilla])
            .actions(&[
                ME.casts(BIDDING),
                Resolve,
                ME.chooses_named("Another creature type"),
                THEM.chooses_named("Another creature type"),
                ME.controls(Card::FeistySpikeling, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
