// Generated from the card store by `just card header`: notes go below the end marker.
//! Possessed Portal {8}
//! Artifact
//!
//! If a player would draw a card, that player skips that draw instead.
//! At the beginning of each end step, each player sacrifices a permanent of their choice unless
//! they discard a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PossessedPortal
    .abilities(&[
        Ability::replacing(&Replacement::draws(Players::EachPlayer)).effect(&sequence(&[])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(
            &each_may_pay(
                each_player(),
                Cost::part(&CostPart::discard(Filter::Any)),
                &sacrifice_chosen(Players::Unpaid, Filter::Any, 1),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PORTAL: &str = Card::PossessedPortal;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Possessed Portal has a player with no library skip their draw")
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[PORTAL])
            .library(P0, &[])
            .library(P1, &[FOREST; 2])
            .hand(P0, &[FOREST])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("Possessed Portal has a player who discards no card sacrifice a permanent")
            .at(3, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[PORTAL])
            .hand(P0, &[FOREST, Card::Swamp])
            .battlefield(P1, &[FOREST])
            .hand(P1, &[FOREST; 2])
            .actions(&[
                advance_to(3, TurnStep::End),
                Resolve,
                ME.picks_up_to(FOREST),
                THEM.done_picking(),
                ME.controls(PORTAL, 1),
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.has_cards(Zone::Hand, 1),
                THEM.controls(FOREST, 0),
                THEM.has_cards(Zone::Hand, 2),
            ]),
    ];
}
