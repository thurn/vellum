// Generated from the card store by `just card header`: notes go below the end marker.
//! Alms Collector {3}{W}
//! Creature — Cat Cleric, 3/4
//!
//! Flash
//! If an opponent would draw two or more cards, instead you and that player each draw a card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlmsCollector
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::splits_opponent_draws())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Alms Collector turns an opponent's draw of two into one card each")
                .interaction(&[Card::CounselOfTheSoratami])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
                .hand(P0, &[Card::CounselOfTheSoratami])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::AlmsCollector])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::CounselOfTheSoratami),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::CounselOfTheSoratami),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: None,
                        count: 1,
                    }),
                ]),
        ];
}
