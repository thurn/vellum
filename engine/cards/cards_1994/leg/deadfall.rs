// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadfall {2}{G}
//! Enchantment
//!
//! Creatures with forestwalk can be blocked as though they didn't have forestwalk.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deadfall
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::BlockDespite(Keywords::FORESTWALK),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WALKER: &str = Card::UnseenWalker;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an opponent blocks a creature with forestwalk beside Deadfall")
                .interaction(&[WALKER])
                .battlefield(P0, &[Card::Deadfall, WALKER])
                .battlefield(P1, &[Prop::Vanilla, Card::Forest])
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
