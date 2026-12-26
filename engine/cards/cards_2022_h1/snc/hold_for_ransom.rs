// Generated from the card store by `just card header`: notes go below the end marker.
//! Hold for Ransom {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block and has "{7}: Hold for Ransom's controller sacrifices
//! it and draws a card. Activate only as a sorcery."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoldForRansom
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        })
        .in_paragraph_before(),
    ])
    .grants(&[Ability::activated(Cost::mana(mana("{7}")))
        .as_a_sorcery()
        .effect(&sequence(&[
            // "Its controller sacrifices it": each one's controller, not the activating player,
            // which `Sacrifice(Objects::Granter)` would ask.
            sacrifice(Objects::Matching(&Objects::Granter, Filter::Any)),
            draw(Players::ControllerOf(Objects::Granter), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
