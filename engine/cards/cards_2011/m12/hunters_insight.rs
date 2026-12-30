// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunter's Insight {2}{G}
//! Instant
//!
//! Choose target creature you control. Whenever that creature deals combat damage to a player or
//! planeswalker this turn, draw that many cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::HuntersInsight
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&delay_with(1, target())),
        // "That creature" is the one the spell targeted.
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::Carried(Filter::Any),
                    Dealing::Combat,
                    DealtTo::PlayerOrPlaneswalker,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Combat damage draws that many cards")
        .battlefield(
            P0,
            &[Card::Forest, Card::Forest, Card::Forest, Card::GoblinPiker],
        )
        .hand(P0, &[Card::HuntersInsight])
        .library(P0, &[Card::Island; 5])
        .actions(&[
            ME.casts(Card::HuntersInsight),
            Resolve,
            ME.passes(),
            ME.attacks_with(Card::GoblinPiker),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.life(18),
            ME.has_cards(Zone::Hand, 2),
        ])];
}
