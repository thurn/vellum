// Generated from the card store by `just card header`: notes go below the end marker.
//! Assassin's Ink {2}{B}{B}
//! Instant
//!
//! This spell costs {1} less to cast if you control an artifact and {1} less to cast if you control
//! an enchantment.
//! Destroy target creature or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT: Filter = Filter::All(&[Filter::Types(Types::ARTIFACT), yours()]);
const ENCHANTMENT: Filter = Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()]);

pub static CARD: CardDef = Printed::AssassinsInk
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&exists(&permanents(ARTIFACT))),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&exists(&permanents(ENCHANTMENT))),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::Types(
                Types::CREATURE.union(Types::PLANESWALKER),
            )))
            .effect(&destroy(target())),
    ])
    .card();
