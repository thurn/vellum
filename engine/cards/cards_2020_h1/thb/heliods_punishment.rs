// Generated from the card store by `just card header`: notes go below the end marker.
//! Heliod's Punishment {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! This Aura enters with four task counters on it.
//! Enchanted creature can't attack or block. It loses all abilities and has "{T}: Remove a task
//! counter from Heliod's Punishment. Then if it has no task counters on it, destroy Heliod's
//! Punishment."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeliodsPunishment
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Task,
            &Amount::Fixed(4),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::LoseAllAbilities, Modification::grant(0)],
        })
        .in_paragraph_before(),
    ])
    .grants(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        remove_counters(Objects::Granter, CounterKind::Task, 1),
        if_then(
            Condition::Not(&Condition::Is(
                Objects::Granter,
                Filter::WithCounter(Some(CounterKind::Task)),
            )),
            &destroy(Objects::Granter),
        ),
    ]))])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
