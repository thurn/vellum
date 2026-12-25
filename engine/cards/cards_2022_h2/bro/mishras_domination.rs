// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra's Domination {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! As long as you control enchanted creature, it gets +2/+2. Otherwise, it can't block.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOU_CONTROL_IT: Condition = Condition::Is(Objects::AttachedTo, Filter::Whose(&Players::You));

pub static CARD: CardDef = Printed::MishrasDomination
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(YOU_CONTROL_IT),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::AttachedTo),
            when: When::Never,
        })
        .only_if(&Condition::Not(&YOU_CONTROL_IT))
        .in_paragraph_before(),
    ])
    .card();
