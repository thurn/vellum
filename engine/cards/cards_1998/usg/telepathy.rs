// Generated from the card store by `just card header`: notes go below the end marker.
//! Telepathy {U}
//! Enchantment
//!
//! Your opponents play with their hands revealed.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Telepathy
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachOpponent,
        what: Governed::Player(PlayerRules::HAND_REVEALED),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    // What a player knows is no assertion of a scenario, so a test of the rules holds that. The
    // hands stay as they are and play goes on.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "An opponent who plays with their hand revealed draws and plays cards as usual",
    )
    .interaction(&[Card::LightningBolt])
    .battlefield(P0, &[Card::Island])
    .hand(P0, &[Card::Telepathy])
    .battlefield(P1, &[Card::Mountain])
    .hand(P1, &[Card::LightningBolt])
    .library(P1, &[Card::Forest])
    .actions(&[
        ME.casts(Card::Telepathy),
        Resolve,
        ME.controls(Card::Telepathy, 1),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.has(Zone::Hand, Card::Forest, 1),
        THEM.casts(Card::LightningBolt),
        THEM.targets_player(ME),
        Resolve,
        ME.life(17),
    ])];
}
