// Generated from the card store by `just card header`: notes go below the end marker.
//! Ur-Drago {3}{U}{U}{B}{B}
//! Legendary Creature — Elemental, 4/4
//!
//! First strike
//! Creatures with swampwalk can be blocked as though they didn't have swampwalk.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrDrago
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::BlockDespite(Keywords::SWAMPWALK),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Ur-Drago blocks a creature with swampwalk")
            .interaction(&[Card::DirtwaterWraith])
            .battlefield(P0, &[Card::DirtwaterWraith])
            .battlefield(P1, &[Card::UrDrago, Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::DirtwaterWraith),
                THEM.chooses(DecisionKind::Blocker, Card::UrDrago),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                ME.has(Zone::Graveyard, Card::DirtwaterWraith, 1),
            ])];
}
