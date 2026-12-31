// Generated from the card store by `just card header`: notes go below the end marker.
//! Crevasse {2}{R}
//! Enchantment
//!
//! Creatures with mountainwalk can be blocked as though they didn't have mountainwalk.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crevasse
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::BlockDespite(Keywords::MOUNTAINWALK),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WALKER: &str = Card::CavernCrawler;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an opponent blocks a creature with mountainwalk beside Crevasse")
                .interaction(&[WALKER])
                .battlefield(P0, &[Card::Crevasse, WALKER])
                .battlefield(P1, &[Prop::Vanilla, Card::Mountain])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(WALKER),
                    THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(20),
                ]),
        ];
}
