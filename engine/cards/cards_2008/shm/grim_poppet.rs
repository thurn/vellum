// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Poppet {7}
//! Artifact Creature — Scarecrow, 4/4
//!
//! This creature enters with three -1/-1 counters on it.
//! Remove a -1/-1 counter from this creature: Put a -1/-1 counter on another target creature.
// End of the generated card header.
// Phase draft 0eaa3e05faab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimPoppet
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::MinusOne)]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
    ])
    .card();
