// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Wall {2}{W}
//! Enchantment
//!
//! Creatures with plainswalk can be blocked as though they didn't have plainswalk.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreatWall
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::BlockDespite(Keywords::PLAINSWALK),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WALKER: &str = Card::BoggartArsonists;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an opponent blocks a creature with plainswalk beside GreatWall")
                .interaction(&[WALKER])
                .battlefield(P0, &[Card::GreatWall, WALKER])
                .battlefield(P1, &[Prop::Vanilla, Card::Plains])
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
