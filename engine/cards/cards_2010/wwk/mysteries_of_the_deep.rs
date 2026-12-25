// Generated from the card store by `just card header`: notes go below the end marker.
//! Mysteries of the Deep {4}{U}
//! Instant
//!
//! Draw two cards.
//! Landfall — If you had a land enter the battlefield under your control this turn, draw three
//! cards instead.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysteriesOfTheDeep
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &draw(you(), 3),
        &draw(you(), 2),
    ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Landfall")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MYSTERIES: &str = Card::MysteriesOfTheDeep;
    const WILDS: &str = Card::EvolvingWilds;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Mysteries of the Deep draws three cards, not five, after a land drop")
            .hand(P0, &[MYSTERIES, Card::Island])
            .battlefield(P0, &[Card::Island; 4])
            .library(P0, &[Card::Island; 7])
            .library(P1, &[Card::Island; 7])
            .actions(&[
                ME.plays(Card::Island),
                ME.casts(MYSTERIES),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
                THEM.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("Mysteries of the Deep sees a land that enters while it is on the stack")
            .interaction(&[WILDS])
            .hand(P0, &[MYSTERIES])
            .battlefield(
                P0,
                &[
                    WILDS,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P0, &[Card::Island; 7])
            .actions(&[
                ME.casts(MYSTERIES),
                ME.activates(WILDS, 0),
                Resolve,
                ME.picks_up_to(Card::Island),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
            ]),
        Scenario::new("Mysteries of the Deep counts a land that has left the battlefield")
            .interaction(&[WILDS])
            .hand(P0, &[MYSTERIES, WILDS])
            .battlefield(P0, &[Card::Island; 5])
            .library(P0, &[MYSTERIES; 7])
            .actions(&[
                ME.plays(WILDS),
                ME.activates(WILDS, 0),
                Resolve,
                ME.has(Zone::Graveyard, WILDS, 1),
                ME.casts(MYSTERIES),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
            ]),
    ];
}
