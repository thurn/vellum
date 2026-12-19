// Generated from the card store by `just card header`: notes go below the end marker.
//! Time Warp {3}{U}{U}
//! Sorcery
//!
//! Target player takes an extra turn after this one.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeWarp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&extra_turn(target_player()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WARP: &str = Card::TimeWarp;

    pub const SCENARIOS: &[Scenario] = &[
        // Only the target takes an extra turn: turn 2 is its caster's, who draws in it.
        Scenario::new("Time Warp gives its caster the next turn")
            .battlefield(P0, &[Card::Island; 5])
            .hand(P0, &[WARP])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(WARP),
                ME.targets_player(ME),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                ME.has(Zone::Hand, Card::Plains, 1),
                THEM.has_cards(Zone::Hand, 0),
            ]),
    ];
}
