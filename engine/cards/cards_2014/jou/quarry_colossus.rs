// Generated from the card store by `just card header`: notes go below the end marker.
//! Quarry Colossus {5}{W}{W}
//! Creature — Giant, 5/6
//!
//! When this creature enters, put target creature into its owner's library just beneath the top X
//! cards of that library, where X is the number of Plains you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuarryColossus
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&put_into_library(
            target(),
            LibraryPosition::Below(&Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Whose(&Players::You),
            ])))),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COLOSSUS: &str = Card::QuarryColossus;
    const BEAR: &str = Prop::GreenCreature;
    const DEEP: &[&str] = &[Card::Island, Card::Swamp, Card::Forest];
    const TWO_PLAINS: &[&str] = &[
        Card::Plains,
        Card::Plains,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // A nonbasic Plains counts, and the borrowed creature goes to its owner's library.
        Scenario::new("Quarry Colossus puts a borrowed creature into its owner's library")
            .interaction(&[Card::ControlMagic, Card::HallowedFountain])
            .seats(3)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::HallowedFountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[COLOSSUS, Card::ControlMagic])
            .battlefield(P2, &[BEAR])
            .library(P0, DEEP)
            .library(P1, DEEP)
            .library(P2, DEEP)
            .actions(&[
                ME.casts(Card::ControlMagic),
                Resolve,
                ME.casts(COLOSSUS),
                Resolve,
                ME.targets(BEAR),
                Resolve,
                Player(P2).library_top(&[Card::Island, Card::Swamp, BEAR, Card::Forest]),
                THEM.library_top(DEEP),
                ME.library_top(DEEP),
            ]),
        Scenario::new("Quarry Colossus with no Plains puts the creature on top")
            .interaction(&[Card::AdarkarWastes])
            .battlefield(
                P0,
                &[
                    Card::AdarkarWastes,
                    Card::AdarkarWastes,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[COLOSSUS])
            .battlefield(P1, &[BEAR])
            .library(P1, DEEP)
            .actions(&[
                ME.casts(COLOSSUS),
                Resolve,
                ME.targets(BEAR),
                Resolve,
                THEM.library_top(&[BEAR, Card::Island]),
            ]),
        Scenario::new("Quarry Colossus puts the creature under a short library")
            .battlefield(P0, TWO_PLAINS)
            .hand(P0, &[COLOSSUS])
            .battlefield(P1, &[BEAR])
            .library(P1, &[Card::Swamp])
            .actions(&[
                ME.casts(COLOSSUS),
                Resolve,
                ME.targets(BEAR),
                Resolve,
                THEM.library_top(&[Card::Swamp, BEAR]),
            ]),
        // The count is read as the ability resolves.
        Scenario::new("Quarry Colossus counts the Plains left as its ability resolves")
            .interaction(&[Card::StripMine])
            .battlefield(P0, TWO_PLAINS)
            .hand(P0, &[COLOSSUS])
            .battlefield(P1, &[BEAR, Card::StripMine])
            .library(P1, DEEP)
            .actions(&[
                ME.casts(COLOSSUS),
                Resolve,
                ME.targets(BEAR),
                THEM.activates(Card::StripMine, 1),
                THEM.targets(Card::Plains),
                Resolve,
                THEM.library_top(&[Card::Island, BEAR, Card::Swamp]),
            ]),
    ];
}
