// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Sliver {3}{W}
//! Creature — Sliver, 3/3
//!
//! Whenever a Sliver deals damage, its controller gains that much life.
// End of the generated card header.
// Provisional (unread 78f128fcd6cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject};

pub static CARD: CardDef = Printed::EssenceSliver
    .abilities(&[Ability::triggered(&Trigger::deals_in_all(
        Subject::A(Filter::Subtype(Subtype::Sliver)),
        Dealing::Any,
    ))
    .effect(&Effect::GainLife {
        player: controller_of(that_card()),
        amount: Amount::Carried,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Player 0 attacks with player 1's Muscle Sliver, so "its controller" and the
        // Sliver's owner are different players.
        Scenario::new("Essence Sliver gives a stolen Sliver's life to its controller")
            .interaction(&[Card::ControlMagic, Card::MuscleSliver])
            .hand(P0, &[Card::ControlMagic])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::EssenceSliver,
                ],
            )
            .battlefield(P1, &[Card::MuscleSliver])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::ControlMagic),
                ME.targets(Card::MuscleSliver),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::MuscleSliver),
                ME.done_attacking(),
                advance_to(3, TurnStep::PostcombatMain),
                ME.life(22),
                THEM.life(18),
            ]),
    ];
}
