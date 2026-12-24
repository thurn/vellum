// Generated from the card store by `just card header`: notes go below the end marker.
//! Choking Restraints {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! {3}{W}{W}, Sacrifice this Aura: Exile enchanted creature.
// End of the generated card header.
// Phase draft d30dbabb75a2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
