// Generated from the card store by `just card header`: notes go below the end marker.
//! Talruum Piper {4}{R}
//! Creature — Minotaur, 3/3
//!
//! All creatures with flying able to block this creature do so.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalruumPiper
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustBlockBy {
            attackers: this(),
            blockers: &Filter::Keywords(Keywords::FLYING),
        },
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Every creature with flying blocks Talruum Piper and the others need not",
            )
            .battlefield(P0, &[Card::TalruumPiper])
            .battlefield(P1, &[Card::WindDrake, Card::WindDrake, Prop::Vanilla])
            .actions(&[
                ME.attacks_with(Card::TalruumPiper),
                THEM.chooses(DecisionKind::Blocker, Card::WindDrake),
                THEM.chooses(DecisionKind::Blocker, Card::WindDrake),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                ME.has(Zone::Graveyard, Card::TalruumPiper, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        ];
}
