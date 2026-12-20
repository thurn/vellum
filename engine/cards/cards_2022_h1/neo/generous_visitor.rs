// Generated from the card store by `just card header`: notes go below the end marker.
//! Generous Visitor {G}
//! Creature — Spirit, 1/1
//!
//! Whenever you cast an enchantment spell, put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft ce8cfc7eb0d8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GenerousVisitor
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .target(&TargetSpec::creature())
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
