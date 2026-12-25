// Generated from the card store by `just card header`: notes go below the end marker.
//! Orysa, Tide Choreographer {4}{U}
//! Legendary Creature — Merfolk Bard, 2/2
//!
//! This spell costs {3} less to cast if creatures you control have total toughness 10 or greater.
//! When Orysa enters, draw two cards.
// End of the generated card header.
// Provisional (unread 0c335c5988e0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrysaTideChoreographer
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(3),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Toughness(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(10),
        )),
        when_enters(&draw(you(), 2)),
    ])
    .card();
