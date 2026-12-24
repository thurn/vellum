// Generated from the card store by `just card header`: notes go below the end marker.
//! Hamza, Guardian of Arashin {4}{G}{W}
//! Legendary Creature — Elephant Warrior, 5/5
//!
//! This spell costs {1} less to cast for each creature you control with a +1/+1 counter on it.
//! Creature spells you cast cost {1} less to cast for each creature you control with a +1/+1
//! counter on it.
// End of the generated card header.
// Provisional (unread 934be2067ed9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HamzaGuardianOfArashin
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])))),
        ))
        .on_the_stack(),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::CREATURE),
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])))),
        )),
    ])
    .card();
