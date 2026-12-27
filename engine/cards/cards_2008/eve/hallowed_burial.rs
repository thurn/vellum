// Generated from the card store by `just card header`: notes go below the end marker.
//! Hallowed Burial {3}{W}{W}
//! Sorcery
//!
//! Put all creatures on the bottom of their owners' libraries.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HallowedBurial
    .abilities(&[Ability::spell().effect(&put_into_library(
        permanents(creature()),
        LibraryPosition::BottomAnyOrder,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BURIAL: &str = Card::HallowedBurial;

    pub const SCENARIOS: &[Scenario] = &[
        // Each library gets one card, so nobody has an order to choose.
        Scenario::new("Hallowed Burial puts each creature in its owner's library")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[BURIAL])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Flier,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(BURIAL),
                Resolve,
                ME.controls(Prop::Flier, 0),
                THEM.controls(Prop::Vanilla, 0),
                ME.controls(Card::Plains, 5),
                ME.has_cards(Zone::Library, 3),
                THEM.has_cards(Zone::Library, 3),
                ME.has(Zone::Graveyard, BURIAL, 1),
            ]),
    ];
}
