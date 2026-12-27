// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonds of Faith {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 as long as it's a Human. Otherwise, it can't attack or block.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const IS_HUMAN: Condition = Condition::Is(Objects::AttachedTo, Filter::Subtype(Subtype::Human));

pub static CARD: CardDef = Printed::BondsOfFaith
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(IS_HUMAN),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        })
        .only_if(&Condition::Not(&IS_HUMAN))
        .in_paragraph_before(),
    ])
    .card();
