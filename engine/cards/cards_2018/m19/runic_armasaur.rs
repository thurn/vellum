// Generated from the card store by `just card header`: notes go below the end marker.
//! Runic Armasaur {1}{G}{G}
//! Creature — Dinosaur, 2/5
//!
//! Whenever an opponent activates an ability of a creature or land that isn't a mana ability, you
//! may draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunicArmasaur
    .abilities(&[Ability::triggered(&Trigger::activates_ability_of(
        each_opponent(),
        Filter::Types(Types::CREATURE.union(Types::LAND)),
    ))
    .effect(&may(you(), &draw(you(), 1)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Runic Armasaur draws when an opponent activates a creature's ability")
            .interaction(&[Card::VisceraSeer])
            .battlefield(P0, &[Card::RunicArmasaur])
            .battlefield(P1, &[Card::VisceraSeer])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                THEM.activates(Card::VisceraSeer, 0),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
        Scenario::new("Runic Armasaur may decline to draw off an opponent's land")
            .interaction(&[Card::EvolvingWilds])
            .battlefield(P0, &[Card::RunicArmasaur])
            .battlefield(P1, &[Card::EvolvingWilds])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                THEM.activates(Card::EvolvingWilds, 0),
                Resolve,
                ME.no(),
                ME.has(Zone::Hand, Card::Island, 0),
            ]),
        Scenario::new("Runic Armasaur ignores its controller's own ability")
            .interaction(&[Card::ShivanDragon])
            .battlefield(
                P0,
                &[Card::RunicArmasaur, Card::ShivanDragon, Card::Mountain],
            )
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.activates(Card::ShivanDragon, 0),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 0),
            ]),
    ];
}
