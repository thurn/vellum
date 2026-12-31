// Generated from the card store by `just card header`: notes go below the end marker.
//! Quagmire {2}{B}
//! Enchantment
//!
//! Creatures with swampwalk can be blocked as though they didn't have swampwalk.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Quagmire
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::BlockDespite(Keywords::SWAMPWALK),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WALKER: &str = Card::DirtwaterWraith;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an opponent blocks a creature with swampwalk beside Quagmire")
                .interaction(&[WALKER])
                .battlefield(P0, &[Card::Quagmire, WALKER])
                .battlefield(P1, &[Prop::Vanilla, Card::Swamp])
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
