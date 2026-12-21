// Generated from the card store by `just card header`: notes go below the end marker.
//! Compulsory Rest {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! Enchanted creature has "{2}, Sacrifice this creature: You gain 2 life."
// End of the generated card header.
// Phase draft 8a98fc573ea0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CompulsoryRest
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
        }),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 2)),
    ])
    .card();
