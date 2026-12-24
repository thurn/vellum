// Generated from the card store by `just card header`: notes go below the end marker.
//! Static Snare {4}{W}
//! Enchantment
//!
//! Flash
//! This spell costs {1} less to cast for each attacking creature.
//! When this enchantment enters, exile target artifact or creature an opponent controls until this
//! enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LESS_PER_ATTACKER: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&permanents(Filter::All(&[
        creature(),
        Filter::Attacking,
    ]))));

pub static CARD: CardDef = Printed::StaticSnare
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&LESS_PER_ATTACKER).on_the_stack(),
        when_enters(&exile_until_this_leaves(target())).target(&TargetSpec::permanent(
            Filter::All(&[
                Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), creature()]),
                Filter::Whose(&Players::EachOpponent),
            ]),
        )),
    ])
    .card();
