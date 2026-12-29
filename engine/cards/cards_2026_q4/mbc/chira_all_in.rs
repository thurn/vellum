// Generated from the card store by `just card header`: notes go below the end marker.
//! Chira, All In {3}{R}
//! Legendary Creature — Human Rogue, 3/3
//!
//! Whenever you discard one or more cards at random, select one or more targets at random, choose
//! one or more modes at random, flip one or more coins, or roll one or more dice, put a +1/+1
//! counter on Chira and create a tapped Treasure token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ChiraAllIn
    .abilities(&[
        Ability::triggered(&Trigger::random_action(Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            create_tapped_tokens(you(), &TREASURE, 1),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHIRA: &str = Card::ChiraAllIn;
    const TREASURE: &str = "Treasure Token";
    const GIANT: &str = Card::ScabClanGiant;
    const YETI: &str = Card::UmaroRagingYeti;

    /// Chira triggered once, and its ability is on the stack: it gets one counter and one tapped
    /// Treasure.
    const ONCE: [Action; 4] = [
        Resolve,
        stack(0),
        ME.counters(CHIRA, CounterKind::PlusOne, 1),
        ME.tapped(TREASURE, 1),
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("three cards discarded at random by each player trigger Chira once")
            .interaction(&[Card::BurningInquiry])
            .battlefield(P0, &[CHIRA, Card::Mountain])
            .hand(P0, &[Card::BurningInquiry])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(Card::BurningInquiry),
                Resolve,
                stack(1),
                ONCE[0],
                ONCE[1],
                ONCE[2],
                ONCE[3],
            ]),
        Scenario::new("a card an opponent discards at random doesn't trigger Chira")
            .interaction(&[Card::HymnToTourach])
            .battlefield(P0, &[CHIRA, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::HymnToTourach])
            .hand(P1, &[Card::Island, Card::Forest, Card::Plains])
            .actions(&[
                ME.casts(Card::HymnToTourach),
                ME.targets_player(THEM),
                Resolve,
                THEM.has_cards(Zone::Hand, 1),
                stack(0),
                ME.counters(CHIRA, CounterKind::PlusOne, 0),
            ]),
        // Edgar makes each player's first coin of the turn come up heads, so each flips one.
        Scenario::new("a coin that nobody wins or loses triggers Chira")
            .interaction(&[Card::ManaClash, Card::EdgarKingOfFigaro])
            .battlefield(P0, &[CHIRA, Card::Mountain, Card::EdgarKingOfFigaro])
            .battlefield(P1, &[Card::EdgarKingOfFigaro])
            .hand(P0, &[Card::ManaClash])
            .actions(&[
                ME.casts(Card::ManaClash),
                Resolve,
                stack(1),
                ONCE[0],
                ONCE[1],
                ONCE[2],
                ONCE[3],
            ]),
        Scenario::new("a die rolled triggers Chira")
            .interaction(&[Card::ContactOtherPlane])
            .rolls(&[5])
            .battlefield(
                P0,
                &[
                    CHIRA,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::ContactOtherPlane])
            .library(P0, &[Card::Island; 4])
            .actions(&[
                ME.casts(Card::ContactOtherPlane),
                Resolve,
                stack(1),
                ONCE[0],
                ONCE[1],
                ONCE[2],
                ONCE[3],
            ]),
        // The ability with the target is put on the stack first, and Chira's above it.
        Scenario::new("a target chosen at random triggers Chira")
            .interaction(&[GIANT])
            .rolls(&[2])
            .permanents(P0, &[Permanent::new(Card::Forest); 5])
            .battlefield(P0, &[CHIRA, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .hand(P0, &[GIANT])
            .actions(&[
                ME.casts(GIANT),
                Resolve,
                stack(2),
                Resolve,
                stack(1),
                ME.counters(CHIRA, CounterKind::PlusOne, 1),
                ME.tapped(TREASURE, 1),
            ]),
        Scenario::new("a mode chosen at random triggers Chira")
            .interaction(&[YETI])
            .battlefield(P0, &[CHIRA, YETI])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                stack(2),
                Resolve,
                stack(1),
                ME.counters(CHIRA, CounterKind::PlusOne, 1),
                ME.tapped(TREASURE, 1),
            ]),
    ];
}
