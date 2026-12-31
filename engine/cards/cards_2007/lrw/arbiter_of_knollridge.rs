// Generated from the card store by `just card header`: notes go below the end marker.
//! Arbiter of Knollridge {6}{W}
//! Creature — Giant Wizard, 5/5
//!
//! Vigilance
//! When this creature enters, each player's life total becomes the highest life total among all
//! players.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Players;

pub static CARD: CardDef = Printed::ArbiterOfKnollridge
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&set_life(
        each_player(),
        Amount::Most(Players::EachPlayer, &Amount::Life(Players::You)),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Arbiter of Knollridge raises both players to the highest life total")
                .interaction(&[Card::Shock])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::Shock, Card::ArbiterOfKnollridge])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::Shock),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::pass(P0),
                    Action::cast(P0, Card::ArbiterOfKnollridge),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::ArbiterOfKnollridge,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 1,
                    }),
                ]),
        ];
}
