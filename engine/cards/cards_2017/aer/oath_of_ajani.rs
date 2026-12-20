// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Ajani {G}{W}
//! Legendary Enchantment
//!
//! When Oath of Ajani enters, put a +1/+1 counter on each creature you control.
//! Planeswalker spells you cast cost {1} less to cast.
// End of the generated card header.
// Phase draft 4b0e9bd0ec31: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OathOfAjani
    .abilities(&[
        when_enters(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::PLANESWALKER),
            SpellCost::Less(1),
        )),
    ])
    .card();
