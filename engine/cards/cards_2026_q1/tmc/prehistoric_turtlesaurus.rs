// Generated from the card store by `just card header`: notes go below the end marker.
//! Prehistoric Turtlesaurus {4}{G}
//! Creature — Mutant Ninja Turtle Dinosaur, 4/5
//!
//! This spell costs {1} less to cast if you control a creature with a +1/+1 counter on it.
//! Vigilance (Attacking doesn't cause this creature to tap.)
// End of the generated card header.
// Provisional (unread 889bdd323a00, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrehistoricTurtlesaurus
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::Less(1),
    ))
    .on_the_stack()
    .only_if(&Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                with_counter(CounterKind::PlusOne),
            ]),
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();
