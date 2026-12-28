// Generated from the card store by `just card header`: notes go below the end marker.
//! Timesifter {5}
//! Artifact
//!
//! At the beginning of each upkeep, each player exiles the top card of their library. The player
//! who exiled the card with the greatest mana value takes an extra turn after this one. If two or
//! more players' cards are tied for greatest, the tied players repeat this process until the tie is
//! broken.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Timesifter
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&Effect::Choice(ChoiceEffect::GreatestExiledTakesExtraTurn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIFTER: &str = Card::Timesifter;

    pub const SCENARIOS: &[Scenario] = &[
        // P1's upkeep on turn 2: P1's card is greater, so P1 also takes turn 3 and draws again.
        Scenario::new("Timesifter gives the greatest mana value the next turn")
            .battlefield(P0, &[SIFTER])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(
                P1,
                &[
                    Prop::Vanilla,
                    Card::Island,
                    Prop::Vanilla,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                THEM.has_cards(Zone::Hand, 2),
            ]),
        // Two cards of mana value 2 tie, and the next two settle it.
        Scenario::new("Timesifter repeats between the tied players")
            .battlefield(P0, &[SIFTER])
            .library(
                P0,
                &[Prop::Vanilla, Card::Island, Card::Island, Card::Island],
            )
            .library(
                P1,
                &[
                    Prop::Instant,
                    Prop::Vanilla,
                    Card::Island,
                    Prop::Vanilla,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                THEM.has(Zone::Exile, Prop::Instant, 1),
                THEM.has_cards(Zone::Hand, 2),
            ]),
    ];
}
