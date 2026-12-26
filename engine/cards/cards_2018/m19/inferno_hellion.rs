// Generated from the card store by `just card header`: notes go below the end marker.
//! Inferno Hellion {3}{R}
//! Creature — Hellion, 7/3
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! At the beginning of each end step, if this creature attacked or blocked this turn, its owner
//! shuffles it into their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernoHellion
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Is(
                this(),
                Filter::AnyOf(&[Filter::AttackedThisTurn, Filter::BlockedThisTurn]),
            ))
            .effect(&shuffle_into(owner_of(this()), this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Inferno Hellion is shuffled away after it attacks")
            .battlefield(P0, &[Card::InfernoHellion])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::InfernoHellion),
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.life(13),
                ME.has(Zone::Battlefield, Card::InfernoHellion, 0),
                ME.has(Zone::Library, Card::InfernoHellion, 1),
            ]),
        Scenario::new("Inferno Hellion is shuffled away at the end step of a turn it blocked")
            .interaction(&[Card::SavannahLions])
            .battlefield(P0, &[Card::SavannahLions])
            .battlefield(P1, &[Card::InfernoHellion])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::SavannahLions),
                THEM.chooses(DecisionKind::Blocker, Card::InfernoHellion),
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.has(Zone::Battlefield, Card::InfernoHellion, 0),
                THEM.has(Zone::Library, Card::InfernoHellion, 1),
            ]),
        // The Hellion that returns is a new object, which hasn't attacked.
        Scenario::new("Inferno Hellion stays after it is blinked")
            .interaction(&[Card::Cloudshift])
            .battlefield(P0, &[Card::InfernoHellion, Card::Plains])
            .hand(P0, &[Card::Cloudshift])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::InfernoHellion),
                ME.casts(Card::Cloudshift),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                ME.has(Zone::Battlefield, Card::InfernoHellion, 1),
            ]),
    ];
}
