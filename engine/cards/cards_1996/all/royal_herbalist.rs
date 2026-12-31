// Generated from the card store by `just card header`: notes go below the end marker.
//! Royal Herbalist {W}
//! Creature — Human Cleric, 1/1
//!
//! {2}, Exile the top card of your library: You gain 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoyalHerbalist
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::ExileTop(1)]))
            .effect(&gain_life(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Each activation is paid on its own, and the second takes the last card.
        Scenario::new("Royal Herbalist pays for two activations with the last two cards")
            .battlefield(
                P0,
                &[
                    Card::RoyalHerbalist,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P0, &[Card::Island; 2])
            // A land to play, so that the player is given priority.
            .hand(P0, &[Card::Island])
            .actions(&[
                ME.activates(Card::RoyalHerbalist, 0),
                ME.activates(Card::RoyalHerbalist, 0),
                ME.has_cards(Zone::Library, 0),
                ME.has_cards(Zone::Exile, 2),
                Resolve,
                Resolve,
                ME.life(22),
                // Two Plains are still untapped: only the empty library stops this.
                ME.can_activate(Card::RoyalHerbalist, false),
            ]),
    ];
}
