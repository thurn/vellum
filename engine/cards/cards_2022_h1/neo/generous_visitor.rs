// Generated from the card store by `just card header`: notes go below the end marker.
//! Generous Visitor {G}
//! Creature — Spirit, 1/1
//!
//! Whenever you cast an enchantment spell, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread ce8cfc7eb0d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GenerousVisitor
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .target(&TargetSpec::creature())
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
