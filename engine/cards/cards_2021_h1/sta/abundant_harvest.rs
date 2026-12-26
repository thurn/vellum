// Generated from the card store by `just card header`: notes go below the end marker.
//! Abundant Harvest {G}
//! Sorcery
//!
//! Choose land or nonland. Reveal cards from the top of your library until you reveal a card of the
//! chosen kind. Put that card into your hand and the rest on the bottom of your library in a random
//! order.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbundantHarvest
    .abilities(&[Ability::spell().effect(&Effect::Choice(
        ChoiceEffect::ChooseLandOrNonlandRevealUntil,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HARVEST: &str = Card::AbundantHarvest;

    pub const SCENARIOS: &[Scenario] = &[
        // "No" chooses nonland: the Island on top is passed over and goes to the bottom.
        Scenario::new("Abundant Harvest for a nonland card passes over the lands")
            .battlefield(P0, &[Card::Forest])
            .hand(P0, &[HARVEST])
            .library(P0, &[Card::Island, Prop::Vanilla, Card::Mountain])
            .actions(&[
                ME.casts(HARVEST),
                Resolve,
                ME.no(),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Library, Card::Island, 1),
                ME.has(Zone::Library, Card::Mountain, 1),
            ]),
    ];
}
