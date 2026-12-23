// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Feeder {B}
//! Creature — Zombie, 1/1
//!
//! This creature can't block.
//! Sacrifice a creature: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 879120f34e3b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionFeeder
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
