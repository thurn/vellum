// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindless Automaton {4}
//! Artifact Creature — Construct, 0/0
//!
//! This creature enters with two +1/+1 counters on it.
//! {1}, Discard a card: Put a +1/+1 counter on this creature.
//! Remove two +1/+1 counters from this creature: Draw a card.
// End of the generated card header.
// Phase draft 83df04595c7e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindlessAutomaton
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(
            CounterKind::PlusOne,
            2,
        )]))
        .effect(&draw(you(), 1)),
    ])
    .card();
