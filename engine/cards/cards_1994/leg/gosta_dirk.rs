// Generated from the card store by `just card header`: notes go below the end marker.
//! Gosta Dirk {3}{W}{W}{U}{U}
//! Legendary Creature — Human Warrior, 4/4
//!
//! First strike
//! Creatures with islandwalk can be blocked as though they didn't have islandwalk.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GostaDirk
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::BlockDespite(Keywords::ISLANDWALK),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Gosta Dirk blocks a creature with islandwalk")
                .interaction(&[Card::MerfolkSpy])
                .battlefield(P0, &[Card::MerfolkSpy])
                .battlefield(P1, &[Card::GostaDirk, Card::Island])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Card::MerfolkSpy),
                    THEM.chooses(DecisionKind::Blocker, Card::GostaDirk),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(20),
                    ME.has(Zone::Graveyard, Card::MerfolkSpy, 1),
                ]),
        ];
}
