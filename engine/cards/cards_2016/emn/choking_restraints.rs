// Generated from the card store by `just card header`: notes go below the end marker.
//! Choking Restraints {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! {3}{W}{W}, Sacrifice this Aura: Exile enchanted creature.
// End of the generated card header.
// Provisional (unread d30dbabb75a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChokingRestraints
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::of(mana("{3}{W}{W}"), &[CostPart::SACRIFICE]))
            .effect(&exile(Objects::AttachedTo)),
    ])
    .card();
