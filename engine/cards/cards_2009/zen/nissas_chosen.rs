// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa's Chosen {G}{G}
//! Creature — Elf Warrior, 2/3
//!
//! If this creature would die, put it on the bottom of its owner's library instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NissasChosen
    .abilities(&[Ability::replacing(
        &Replacement::THIS_DIES_TO_LIBRARY_BOTTOM,
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHOSEN: &str = Card::NissasChosen;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // It never died (CR 614.6), so Blood Artist sees nothing.
        Scenario::new("Nissa's Chosen goes to the bottom of the library instead of dying")
            .interaction(&[Card::BloodArtist, BOLT])
            .battlefield(P0, &[CHOSEN, Card::BloodArtist, Card::Mountain])
            .hand(P0, &[BOLT])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(CHOSEN),
                Resolve,
                ME.library_top(&[Card::Island, CHOSEN]),
                ME.has(Zone::Graveyard, CHOSEN, 0),
                ME.life(20),
                THEM.life(20),
            ]),
        Scenario::new("A stolen Nissa's Chosen goes to its owner's library")
            .interaction(&[Card::ActOfTreason, BOLT])
            .battlefield(P0, &[Card::Mountain; 4])
            .battlefield(P1, &[CHOSEN])
            .hand(P0, &[Card::ActOfTreason, BOLT])
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                Resolve,
                ME.casts(BOLT),
                ME.targets(CHOSEN),
                Resolve,
                THEM.library_top(&[Card::Island, CHOSEN]),
                ME.library_top(&[Card::Plains]),
                ME.has_cards(Zone::Library, 1),
            ]),
        Scenario::new("Nissa's Chosen is exiled as any creature is")
            .interaction(&[Card::SwordsToPlowshares])
            .battlefield(P0, &[CHOSEN, Card::Plains])
            .hand(P0, &[Card::SwordsToPlowshares])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(Card::SwordsToPlowshares),
                Resolve,
                ME.has(Zone::Exile, CHOSEN, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
    ];
}
