// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonlight Bargain {3}{B}{B}
//! Instant
//!
//! Look at the top five cards of your library. For each card, put that card into your graveyard
//! unless you pay 2 life. Then put the rest into your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonlightBargain
    .abilities(&[Ability::spell().effect(&sequence(&[
        look_at(you(), top_of_library(&Players::You, 5)),
        for_each_object(
            Objects::LookedAt,
            &unless(
                &put_into_graveyard(Objects::Each),
                you(),
                Cost::part(&CostPart::Life(2)),
            ),
        ),
        return_to_hand(Objects::LookedAt),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BARGAIN: &str = Card::MoonlightBargain;

    pub const SCENARIOS: &[Scenario] = &[
        // One card is paid for and ends in hand; the other four go to the graveyard.
        Scenario::new("Moonlight Bargain: one card kept for 2 life")
            .hand(P0, &[BARGAIN])
            .battlefield(P0, &[Card::Swamp; 5])
            .library(
                P0,
                &[
                    Card::Plains,
                    Card::Island,
                    Card::Forest,
                    Card::Swamp,
                    Card::Mountain,
                ],
            )
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.casts(BARGAIN),
                Resolve,
                ME.yes(),
                ME.no(),
                ME.no(),
                ME.no(),
                ME.no(),
                ME.life(18),
                ME.has_cards(Zone::Hand, 1),
                ME.has_cards(Zone::Graveyard, 5),
            ]),
    ];
}
