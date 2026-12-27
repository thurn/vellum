// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Archivist {1}{U}{U}
//! Creature — Vedalken Wizard, 2/2
//!
//! {U}, {T}: Each player discards their hand, then draws cards equal to the greatest number of
//! cards a player discarded this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The number is that of cards discarded, counted by the hand each left, so a player who can't
/// be made to discard adds nothing to it.
pub static CARD: CardDef = Printed::JacesArchivist
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP])).effect(&sequence(&[
            discard_cards(hand_of(&each_player())),
            Effect::Draw {
                player: each_player(),
                count: Amount::Most(
                    Players::EachPlayer,
                    &Amount::DiscardedThisWayBy(Players::You),
                ),
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARCHIVIST: &str = Card::JacesArchivist;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Jace's Archivist has each player draw the greatest number discarded")
            .battlefield(P0, &[ARCHIVIST, Card::Island])
            .hand(P0, &[Card::Forest])
            .hand(P1, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Swamp; 3])
            .actions(&[
                ME.activates(ARCHIVIST, 0),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 3),
                THEM.has(Zone::Hand, Card::Swamp, 3),
            ]),
        // Tamiyo's controller can't be made to discard, so their hand does not count.
        Scenario::new("Jace's Archivist counts only the cards that were discarded")
            .interaction(&[Card::TamiyoCollectorOfTales])
            .battlefield(P0, &[ARCHIVIST, Card::Island])
            .hand(P0, &[Card::Forest])
            .battlefield(P1, &[Card::TamiyoCollectorOfTales])
            .hand(P1, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Swamp; 3])
            .actions(&[
                ME.activates(ARCHIVIST, 0),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
                THEM.has(Zone::Hand, Card::Swamp, 1),
                THEM.has(Zone::Hand, Card::Mountain, 3),
            ]),
    ];
}
