// Generated from the card store by `just card header`: notes go below the end marker.
//! Junk Golem {4}
//! Artifact Creature — Golem, 0/0
//!
//! This creature enters with three +1/+1 counters on it.
//! At the beginning of your upkeep, sacrifice this creature unless you remove a +1/+1 counter from
//! it.
//! {1}, Discard a card: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JunkGolem
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &remove_counters(this(), CounterKind::PlusOne, 1)),
            if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
        ])),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
